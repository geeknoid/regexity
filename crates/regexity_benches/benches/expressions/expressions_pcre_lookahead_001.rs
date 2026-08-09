//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_lookahead_001";
regexity::regex!(
    Native0,
    "(<)(template)\\b(?=[^>]*lang=('liquid'|\"liquid\"))(?![^/>]*/>\\s*$)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "(<)(template)\\b(?=[^>]*lang=('jade'|\"jade\"|'pug'|\"pug\"))(?![^/>]*/>\\s*$)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "(<<|>>|&(?=[a-zA-Z_]|@\\\")|\\|(?=[^\\|])|\\^|~)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "(?![\\t\\r\\n])[[:cntrl:]]", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "(?:[^a-zA-Z0-9_\\-\\.~!\\$&'\\(\\)\\*\\+,;=%:@\\/\\?]+|%(?![A-Fa-f0-9]{2}))",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "(?:[^a-zA-Z0-9_\\-\\.~!\\$&'\\(\\)\\*\\+,;=]+|%(?![A-Fa-f0-9]{2}))",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "(?:[^a-zA-Z0-9_\\-\\.~:@&=\\+\\$,\\/;%]+|%(?![A-Fa-f0-9]{2}))",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "(?=</template>)", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "(?=[^[:space:]\\n#;\\[\\]{}|$'\"])",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "(?=\\s*$)|(?=\\s*;)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "(?=\\s*[\\n#;\\[\\]{}])", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "(?=\\s*do\\b|\\s*[=;]|\\s*$)", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "(?=^</template>)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "(?ix)\n        \\b(\\d+)(g|h|:)(\\d{1,2})(?:\\s*(phút|p|m|giây|s|g))?\\b(?![.,]\\d)\n    ",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "(?x)(?!(?:[0-9A-Za-z_]))", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "(?i)(?=(run|quit)(\\s|/\\*.*?\\*/)*;|(data|proc|%macro)\\b[^;]*;)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "(?i)(?=quit(\\s|/\\*.*?\\*/)*;|(data|proc|%macro)\\b[^;]*;)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "(?i)(quit(\\s|/\\*.*?\\*/)*;|(?=(data|proc|%macro)\\b[^;]*;))",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "(?x)@[a-z][0-9A-Za-z_]* (?:(?!(?:[0-9A-Za-z_])))",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "(?x)\\b [A-Za-z][0-9A-Za-z_]* (?:(?!(?:[0-9A-Za-z_])))",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "(?x)\\b [a-z][0-9A-Za-z_]* (?:(?!(?:[0-9A-Za-z_])))",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "(?x)\\b [A-Z][0-9A-Za-z_]* (?:(?!(?:[0-9A-Za-z_])))",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "(?x)\\b(?:_)(?:(?!(?:[0-9A-Za-z_])))",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "(?x)\\b(?:and)(?:(?!(?:[0-9A-Za-z_])))",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "(?i)\\b(\\d{1,2}):(\\d{2})\\b(?!\\s*(?:am|pm|a\\.m\\.|p\\.m\\.|malam|petang))(?!.*%)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "([-+]?[0-9]+(?:(\\.|(?=[eEM]))[0-9]*([eE][-+]?[0-9]+)?)M?)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "([^!\\$%&'()*+,.\\/\\w:=\\@_`~-]|%(?![a-fA-F0-9]{2}))",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Native27, "([^\\n]\\n)(?=[^\\n])", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "([A-Z])(?=[A-Z][a-z])|([a-z\\d])(?=[A-Z])",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "([A-Z]+)(?=[A-Z][a-z])|([a-z\\d])(?=[A-Z])",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native31, "(\\$if|\\$else)(?=\\s*\\()", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 777usize,
        id: "f2fbf8247bcd4e40",
        pattern: "(<)(template)\\b(?=[^>]*lang=('liquid'|\"liquid\"))(?![^/>]*/>\\s*$)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/vuejs/vetur/blob/96aaa707f8ca629f0883c57a47adb0e58995936d/syntaxes/vue.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_0),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (<)(template)\\b(?=[^>]*lang=('liquid'|\"liquid\"))(?![^/>]*/>\\s*$)\n                   ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 776usize,
        id: "806088697d44cd0c",
        pattern: "(<)(template)\\b(?=[^>]*lang=('jade'|\"jade\"|'pug'|\"pug\"))(?![^/>]*/>\\s*$)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/vuejs/vetur/blob/96aaa707f8ca629f0883c57a47adb0e58995936d/syntaxes/vue.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_1),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (<)(template)\\b(?=[^>]*lang=('jade'|\"jade\"|'pug'|\"pug\"))(?![^/>]*/>\\s*$)\n                   ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 784usize,
        id: "92c34b029b85acdf",
        pattern: "(<<|>>|&(?=[a-zA-Z_]|@\\\")|\\|(?=[^\\|])|\\^|~)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/ziglang/sublime-zig-language/blob/c16d871ccccb3749f5a4b824f3fd44b143114565/Syntaxes/Zig.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_2),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (<<|>>|&(?=[a-zA-Z_]|@\\\")|\\|(?=[^\\|])|\\^|~)\n            ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 827usize,
        id: "68c3d5eb65a1ec99",
        pattern: "(?![\\t\\r\\n])[[:cntrl:]]",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/Util.pm",
        dialect: "pcre",
        native: Some(native_count_3),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?![\\t\\r\\n])[[:cntrl:]]\n    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 950usize,
        id: "1e690c4eaafec6cd",
        pattern: "(?:[^a-zA-Z0-9_\\-\\.~!\\$&'\\(\\)\\*\\+,;=%:@\\/\\?]+|%(?![A-Fa-f0-9]{2}))",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Framework/Uri/UriPartsFilter.php",
        dialect: "pcre",
        native: Some(native_count_4),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?:[^a-zA-Z0-9_\\-\\.~!\\$&'\\(\\)\\*\\+,;=%:@\\/\\?]+|%(?![A-Fa-f0-9]{2}))\n                                                   ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 951usize,
        id: "a478a3cb1a91e66c",
        pattern: "(?:[^a-zA-Z0-9_\\-\\.~!\\$&'\\(\\)\\*\\+,;=]+|%(?![A-Fa-f0-9]{2}))",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Framework/Uri/UriPartsFilter.php",
        dialect: "pcre",
        native: Some(native_count_5),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?:[^a-zA-Z0-9_\\-\\.~!\\$&'\\(\\)\\*\\+,;=]+|%(?![A-Fa-f0-9]{2}))\n                                            ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 952usize,
        id: "5fa9e6d5879c8cab",
        pattern: "(?:[^a-zA-Z0-9_\\-\\.~:@&=\\+\\$,\\/;%]+|%(?![A-Fa-f0-9]{2}))",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Framework/Uri/UriPartsFilter.php",
        dialect: "pcre",
        native: Some(native_count_6),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?:[^a-zA-Z0-9_\\-\\.~:@&=\\+\\$,\\/;%]+|%(?![A-Fa-f0-9]{2}))\n                                         ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 1380usize,
        id: "86f61ab637b5df05",
        pattern: "(?=</template>)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/vuejs/vetur/blob/96aaa707f8ca629f0883c57a47adb0e58995936d/syntaxes/vue.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_7),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?=</template>)\n    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 1384usize,
        id: "91920ff575eb8057",
        pattern: "(?=[^[:space:]\\n#;\\[\\]{}|$'\"])",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/d2lang/d2-vscode/blob/23346fb575b1eb309b75a331315d4424e99a2fb1/syntaxes/d2.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_8),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?=[^[:space:]\\n#;\\[\\]{}|$'\"])\n    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 1386usize,
        id: "eeb33896ecac2d6c",
        pattern: "(?=\\s*$)|(?=\\s*;)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/NightrainsRbx/RobloxLsp/blob/772b521ab63256bf93bbaa22218d985d8191649d/syntaxes/lua.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_9),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?=\\s*$)|(?=\\s*;)\n    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 1387usize,
        id: "2a326dacec8b68dd",
        pattern: "(?=\\s*[\\n#;\\[\\]{}])",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/d2lang/d2-vscode/blob/23346fb575b1eb309b75a331315d4424e99a2fb1/syntaxes/d2.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_10),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?=\\s*[\\n#;\\[\\]{}])\n    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 1388usize,
        id: "2211cdc9ed852588",
        pattern: "(?=\\s*do\\b|\\s*[=;]|\\s*$)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/NightrainsRbx/RobloxLsp/blob/772b521ab63256bf93bbaa22218d985d8191649d/syntaxes/lua.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_11),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?=\\s*do\\b|\\s*[=;]|\\s*$)\n    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 1389usize,
        id: "bee571613c7f26d1",
        pattern: "(?=^</template>)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/vuejs/vetur/blob/96aaa707f8ca629f0883c57a47adb0e58995936d/syntaxes/vue.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_12),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?=^</template>)\n    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 14331usize,
        id: "e380d42038419c12",
        pattern: "(?ix)\n        \\b(\\d+)(g|h|:)(\\d{1,2})(?:\\s*(phút|p|m|giây|s|g))?\\b(?![.,]\\d)\n    ",
        engine: "Rust fancy-regex",
        url: "https://github.com/pnnbao97/sea-g2p/blob/ee2e80b0ac47f1d9403f5c5fd88ecd6265e4e6b1/src/lang/vi/datestime.rs#L82",
        dialect: "pcre",
        native: Some(native_count_13),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n1: (?ix)\n2:         \\b(\\d+)(g|h|:)(\\d{1,2})(?:\\s*(phút|p|m|giây|s|g))?\\b(?![.,]\\d)\n                                                               ^^^\n3:     \n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 1766usize,
        id: "45b99c964a63094d",
        pattern: "(?x)(?!(?:[0-9A-Za-z_]))",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/github/vscode-codeql/blob/f50e5f2756331d89a6b89e53dd28dbb3c903c4cc/syntaxes/ql.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_14),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?x)(?!(?:[0-9A-Za-z_]))\n        ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 1453usize,
        id: "4986fe7db008ea80",
        pattern: "(?i)(?=(run|quit)(\\s|/\\*.*?\\*/)*;|(data|proc|%macro)\\b[^;]*;)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/sassoftware/vscode-sas-extension/blob/e9d293261f0415de663af643374e52c92c7bf719/syntaxes/sas.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_15),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?i)(?=(run|quit)(\\s|/\\*.*?\\*/)*;|(data|proc|%macro)\\b[^;]*;)\n        ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 1454usize,
        id: "22399b1b3bd60950",
        pattern: "(?i)(?=quit(\\s|/\\*.*?\\*/)*;|(data|proc|%macro)\\b[^;]*;)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/sassoftware/vscode-sas-extension/blob/e9d293261f0415de663af643374e52c92c7bf719/syntaxes/sas.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_16),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?i)(?=quit(\\s|/\\*.*?\\*/)*;|(data|proc|%macro)\\b[^;]*;)\n        ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 1470usize,
        id: "17d75a99903ff451",
        pattern: "(?i)(quit(\\s|/\\*.*?\\*/)*;|(?=(data|proc|%macro)\\b[^;]*;))",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/sassoftware/vscode-sas-extension/blob/e9d293261f0415de663af643374e52c92c7bf719/syntaxes/sas.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_17),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?i)(quit(\\s|/\\*.*?\\*/)*;|(?=(data|proc|%macro)\\b[^;]*;))\n                              ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 1770usize,
        id: "b735ef78f691fd30",
        pattern: "(?x)@[a-z][0-9A-Za-z_]* (?:(?!(?:[0-9A-Za-z_])))",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/github/vscode-codeql/blob/f50e5f2756331d89a6b89e53dd28dbb3c903c4cc/syntaxes/ql.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_18),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?x)@[a-z][0-9A-Za-z_]* (?:(?!(?:[0-9A-Za-z_])))\n                               ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 1774usize,
        id: "31f2eb4b68a8cef2",
        pattern: "(?x)\\b [A-Za-z][0-9A-Za-z_]* (?:(?!(?:[0-9A-Za-z_])))",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/github/vscode-codeql/blob/f50e5f2756331d89a6b89e53dd28dbb3c903c4cc/syntaxes/ql.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_19),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?x)\\b [A-Za-z][0-9A-Za-z_]* (?:(?!(?:[0-9A-Za-z_])))\n                                    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 1775usize,
        id: "6fd06fc25b9ee5e2",
        pattern: "(?x)\\b [a-z][0-9A-Za-z_]* (?:(?!(?:[0-9A-Za-z_])))",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/github/vscode-codeql/blob/f50e5f2756331d89a6b89e53dd28dbb3c903c4cc/syntaxes/ql.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_20),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?x)\\b [a-z][0-9A-Za-z_]* (?:(?!(?:[0-9A-Za-z_])))\n                                 ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 1773usize,
        id: "9f80f6babb46ab22",
        pattern: "(?x)\\b [A-Z][0-9A-Za-z_]* (?:(?!(?:[0-9A-Za-z_])))",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/github/vscode-codeql/blob/f50e5f2756331d89a6b89e53dd28dbb3c903c4cc/syntaxes/ql.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_21),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?x)\\b [A-Z][0-9A-Za-z_]* (?:(?!(?:[0-9A-Za-z_])))\n                                 ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 1776usize,
        id: "27ab210db93aea80",
        pattern: "(?x)\\b(?:_)(?:(?!(?:[0-9A-Za-z_])))",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/github/vscode-codeql/blob/f50e5f2756331d89a6b89e53dd28dbb3c903c4cc/syntaxes/ql.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_22),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?x)\\b(?:_)(?:(?!(?:[0-9A-Za-z_])))\n                  ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 1777usize,
        id: "02c95d5683be7eec",
        pattern: "(?x)\\b(?:and)(?:(?!(?:[0-9A-Za-z_])))",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/github/vscode-codeql/blob/f50e5f2756331d89a6b89e53dd28dbb3c903c4cc/syntaxes/ql.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_23),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?x)\\b(?:and)(?:(?!(?:[0-9A-Za-z_])))\n                    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 14782usize,
        id: "51b4ab40d1a49e44",
        pattern: "(?i)\\b(\\d{1,2}):(\\d{2})\\b(?!\\s*(?:am|pm|a\\.m\\.|p\\.m\\.|malam|petang))(?!.*%)",
        engine: "Rust fancy-regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/normalize.rs#L94",
        dialect: "pcre",
        native: Some(native_count_24),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?i)\\b(\\d{1,2}):(\\d{2})\\b(?!\\s*(?:am|pm|a\\.m\\.|p\\.m\\.|malam|petang))(?!.*%)\n                             ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 2305usize,
        id: "3654c50d64246a0d",
        pattern: "([-+]?[0-9]+(?:(\\.|(?=[eEM]))[0-9]*([eE][-+]?[0-9]+)?)M?)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/BetterThanTomorrow/calva/blob/4c99d3ef0415ed87eba8c657d9da1db153a461f8/clojure.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_25),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ([-+]?[0-9]+(?:(\\.|(?=[eEM]))[0-9]*([eE][-+]?[0-9]+)?)M?)\n                       ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 2459usize,
        id: "fc33e890c11b012c",
        pattern: "([^!\\$%&'()*+,.\\/\\w:=\\@_`~-]|%(?![a-fA-F0-9]{2}))",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/Git/SVN/Utils.pm",
        dialect: "pcre",
        native: Some(native_count_26),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ([^!\\$%&'()*+,.\\/\\w:=\\@_`~-]|%(?![a-fA-F0-9]{2}))\n                                  ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 2519usize,
        id: "394a34d838865f69",
        pattern: "([^\\n]\\n)(?=[^\\n])",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionview/lib/action_view/helpers/text_helper.rb",
        dialect: "pcre",
        native: Some(native_count_27),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ([^\\n]\\n)(?=[^\\n])\n             ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 2361usize,
        id: "1124600a0dca3cd5",
        pattern: "([A-Z])(?=[A-Z][a-z])|([a-z\\d])(?=[A-Z])",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/utils.rb",
        dialect: "pcre",
        native: Some(native_count_28),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ([A-Z])(?=[A-Z][a-z])|([a-z\\d])(?=[A-Z])\n           ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 2365usize,
        id: "82a69e6517d0dcfe",
        pattern: "([A-Z]+)(?=[A-Z][a-z])|([a-z\\d])(?=[A-Z])",
        engine: "Ruby Onigmo",
        url: "https://github.com/rubocop/rubocop/blob/503d95b7ae5b714a01c58e542194ec6f3be03213/tasks/changelog.rb",
        dialect: "pcre",
        native: Some(native_count_29),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ([A-Z]+)(?=[A-Z][a-z])|([a-z\\d])(?=[A-Z])\n            ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 2379usize,
        id: "4cc02d47aa30b59a",
        pattern: "([AUO])\\u{0308}(?=\\p{Ll})",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/String/AbstractUnicodeString.php",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 9: malformed hex escape"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ([AUO])\\u{0308}(?=\\p{Ll})\n                   ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 2584usize,
        id: "576900f077d6e478",
        pattern: "(\\$if|\\$else)(?=\\s*\\()",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/vlang/vscode-vlang/blob/cd91c608ea6852ec2f258a3552d27d65f665f470/syntaxes/v.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_31),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (\\$if|\\$else)(?=\\s*\\()\n                 ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_f2fbf8247bcd4e40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F2FBF8247BCD4E40,
        GROUP_NAME,
        "count_pcre_template_b_lang_liquid_f2fbf8247bcd4e40"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f2fbf8247bcd4e40)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f2fbf8247bcd4e40)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f2fbf8247bcd4e40)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f2fbf8247bcd4e40)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f2fbf8247bcd4e40)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f2fbf8247bcd4e40)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f2fbf8247bcd4e40)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f2fbf8247bcd4e40)]
    #[bench::space_run(args = (8usize), setup = setup_native_f2fbf8247bcd4e40)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f2fbf8247bcd4e40)]
    #[bench::alternating(args = (10usize), setup = setup_native_f2fbf8247bcd4e40)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f2fbf8247bcd4e40)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f2fbf8247bcd4e40)]
    fn native_f2fbf8247bcd4e40(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f2fbf8247bcd4e40"
        );
        std::hint::black_box(result)
    }
    fn setup_native_806088697d44cd0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_806088697D44CD0C,
        GROUP_NAME,
        "count_pcre_template_b_lang_jade_806088697d44cd0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_806088697d44cd0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_806088697d44cd0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_806088697d44cd0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_806088697d44cd0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_806088697d44cd0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_806088697d44cd0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_806088697d44cd0c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_806088697d44cd0c)]
    #[bench::space_run(args = (8usize), setup = setup_native_806088697d44cd0c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_806088697d44cd0c)]
    #[bench::alternating(args = (10usize), setup = setup_native_806088697d44cd0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_806088697d44cd0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_806088697d44cd0c)]
    fn native_806088697d44cd0c(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_806088697d44cd0c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_92c34b029b85acdf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_92C34B029B85ACDF,
        GROUP_NAME,
        "count_pcre_a_za_z_92c34b029b85acdf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_92c34b029b85acdf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_92c34b029b85acdf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_92c34b029b85acdf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_92c34b029b85acdf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_92c34b029b85acdf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_92c34b029b85acdf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_92c34b029b85acdf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_92c34b029b85acdf)]
    #[bench::space_run(args = (8usize), setup = setup_native_92c34b029b85acdf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_92c34b029b85acdf)]
    #[bench::alternating(args = (10usize), setup = setup_native_92c34b029b85acdf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_92c34b029b85acdf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_92c34b029b85acdf)]
    fn native_92c34b029b85acdf(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_92c34b029b85acdf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_68c3d5eb65a1ec99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_68C3D5EB65A1EC99,
        GROUP_NAME,
        "count_pcre_t_r_n_cntrl_68c3d5eb65a1ec99"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_68c3d5eb65a1ec99)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_68c3d5eb65a1ec99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_68c3d5eb65a1ec99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_68c3d5eb65a1ec99)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_68c3d5eb65a1ec99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_68c3d5eb65a1ec99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_68c3d5eb65a1ec99)]
    #[bench::zero_run(args = (7usize), setup = setup_native_68c3d5eb65a1ec99)]
    #[bench::space_run(args = (8usize), setup = setup_native_68c3d5eb65a1ec99)]
    #[bench::newline_run(args = (9usize), setup = setup_native_68c3d5eb65a1ec99)]
    #[bench::alternating(args = (10usize), setup = setup_native_68c3d5eb65a1ec99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_68c3d5eb65a1ec99)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_68c3d5eb65a1ec99)]
    fn native_68c3d5eb65a1ec99(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_68c3d5eb65a1ec99"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1e690c4eaafec6cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1E690C4EAAFEC6CD,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_1e690c4eaafec6cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1e690c4eaafec6cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1e690c4eaafec6cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1e690c4eaafec6cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1e690c4eaafec6cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1e690c4eaafec6cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1e690c4eaafec6cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1e690c4eaafec6cd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1e690c4eaafec6cd)]
    #[bench::space_run(args = (8usize), setup = setup_native_1e690c4eaafec6cd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1e690c4eaafec6cd)]
    #[bench::alternating(args = (10usize), setup = setup_native_1e690c4eaafec6cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1e690c4eaafec6cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1e690c4eaafec6cd)]
    fn native_1e690c4eaafec6cd(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1e690c4eaafec6cd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a478a3cb1a91e66c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A478A3CB1A91E66C,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_a478a3cb1a91e66c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a478a3cb1a91e66c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a478a3cb1a91e66c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a478a3cb1a91e66c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a478a3cb1a91e66c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a478a3cb1a91e66c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a478a3cb1a91e66c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a478a3cb1a91e66c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a478a3cb1a91e66c)]
    #[bench::space_run(args = (8usize), setup = setup_native_a478a3cb1a91e66c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a478a3cb1a91e66c)]
    #[bench::alternating(args = (10usize), setup = setup_native_a478a3cb1a91e66c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a478a3cb1a91e66c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a478a3cb1a91e66c)]
    fn native_a478a3cb1a91e66c(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a478a3cb1a91e66c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5fa9e6d5879c8cab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5FA9E6D5879C8CAB,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_5fa9e6d5879c8cab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5fa9e6d5879c8cab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5fa9e6d5879c8cab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5fa9e6d5879c8cab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5fa9e6d5879c8cab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5fa9e6d5879c8cab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5fa9e6d5879c8cab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5fa9e6d5879c8cab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5fa9e6d5879c8cab)]
    #[bench::space_run(args = (8usize), setup = setup_native_5fa9e6d5879c8cab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5fa9e6d5879c8cab)]
    #[bench::alternating(args = (10usize), setup = setup_native_5fa9e6d5879c8cab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5fa9e6d5879c8cab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5fa9e6d5879c8cab)]
    fn native_5fa9e6d5879c8cab(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5fa9e6d5879c8cab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_86f61ab637b5df05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_86F61AB637B5DF05,
        GROUP_NAME,
        "count_pcre_template_86f61ab637b5df05"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_86f61ab637b5df05)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_86f61ab637b5df05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_86f61ab637b5df05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_86f61ab637b5df05)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_86f61ab637b5df05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_86f61ab637b5df05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_86f61ab637b5df05)]
    #[bench::zero_run(args = (7usize), setup = setup_native_86f61ab637b5df05)]
    #[bench::space_run(args = (8usize), setup = setup_native_86f61ab637b5df05)]
    #[bench::newline_run(args = (9usize), setup = setup_native_86f61ab637b5df05)]
    #[bench::alternating(args = (10usize), setup = setup_native_86f61ab637b5df05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_86f61ab637b5df05)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_86f61ab637b5df05)]
    fn native_86f61ab637b5df05(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_86f61ab637b5df05"
        );
        std::hint::black_box(result)
    }
    fn setup_native_91920ff575eb8057(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_91920FF575EB8057,
        GROUP_NAME,
        "count_pcre_space_n_91920ff575eb8057"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_91920ff575eb8057)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_91920ff575eb8057)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_91920ff575eb8057)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_91920ff575eb8057)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_91920ff575eb8057)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_91920ff575eb8057)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_91920ff575eb8057)]
    #[bench::zero_run(args = (7usize), setup = setup_native_91920ff575eb8057)]
    #[bench::space_run(args = (8usize), setup = setup_native_91920ff575eb8057)]
    #[bench::newline_run(args = (9usize), setup = setup_native_91920ff575eb8057)]
    #[bench::alternating(args = (10usize), setup = setup_native_91920ff575eb8057)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_91920ff575eb8057)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_91920ff575eb8057)]
    fn native_91920ff575eb8057(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_91920ff575eb8057"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eeb33896ecac2d6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_EEB33896ECAC2D6C, GROUP_NAME, "count_pcre_s_s_eeb33896ecac2d6c")]
    #[bench::empty(args = (0usize), setup = setup_native_eeb33896ecac2d6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eeb33896ecac2d6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eeb33896ecac2d6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eeb33896ecac2d6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eeb33896ecac2d6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eeb33896ecac2d6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eeb33896ecac2d6c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eeb33896ecac2d6c)]
    #[bench::space_run(args = (8usize), setup = setup_native_eeb33896ecac2d6c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eeb33896ecac2d6c)]
    #[bench::alternating(args = (10usize), setup = setup_native_eeb33896ecac2d6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eeb33896ecac2d6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eeb33896ecac2d6c)]
    fn native_eeb33896ecac2d6c(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eeb33896ecac2d6c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2a326dacec8b68dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_2A326DACEC8B68DD, GROUP_NAME, "count_pcre_s_n_2a326dacec8b68dd")]
    #[bench::empty(args = (0usize), setup = setup_native_2a326dacec8b68dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2a326dacec8b68dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2a326dacec8b68dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2a326dacec8b68dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2a326dacec8b68dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2a326dacec8b68dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2a326dacec8b68dd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2a326dacec8b68dd)]
    #[bench::space_run(args = (8usize), setup = setup_native_2a326dacec8b68dd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2a326dacec8b68dd)]
    #[bench::alternating(args = (10usize), setup = setup_native_2a326dacec8b68dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2a326dacec8b68dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2a326dacec8b68dd)]
    fn native_2a326dacec8b68dd(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2a326dacec8b68dd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2211cdc9ed852588(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2211CDC9ED852588,
        GROUP_NAME,
        "count_pcre_s_do_b_s_2211cdc9ed852588"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2211cdc9ed852588)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2211cdc9ed852588)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2211cdc9ed852588)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2211cdc9ed852588)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2211cdc9ed852588)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2211cdc9ed852588)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2211cdc9ed852588)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2211cdc9ed852588)]
    #[bench::space_run(args = (8usize), setup = setup_native_2211cdc9ed852588)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2211cdc9ed852588)]
    #[bench::alternating(args = (10usize), setup = setup_native_2211cdc9ed852588)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2211cdc9ed852588)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2211cdc9ed852588)]
    fn native_2211cdc9ed852588(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2211cdc9ed852588"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bee571613c7f26d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BEE571613C7F26D1,
        GROUP_NAME,
        "count_pcre_template_bee571613c7f26d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bee571613c7f26d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bee571613c7f26d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bee571613c7f26d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bee571613c7f26d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bee571613c7f26d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bee571613c7f26d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bee571613c7f26d1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bee571613c7f26d1)]
    #[bench::space_run(args = (8usize), setup = setup_native_bee571613c7f26d1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bee571613c7f26d1)]
    #[bench::alternating(args = (10usize), setup = setup_native_bee571613c7f26d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bee571613c7f26d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bee571613c7f26d1)]
    fn native_bee571613c7f26d1(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bee571613c7f26d1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e380d42038419c12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E380D42038419C12,
        GROUP_NAME,
        "count_pcre_ix_b_d_g_e380d42038419c12"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e380d42038419c12)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e380d42038419c12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e380d42038419c12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e380d42038419c12)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e380d42038419c12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e380d42038419c12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e380d42038419c12)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e380d42038419c12)]
    #[bench::space_run(args = (8usize), setup = setup_native_e380d42038419c12)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e380d42038419c12)]
    #[bench::alternating(args = (10usize), setup = setup_native_e380d42038419c12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e380d42038419c12)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e380d42038419c12)]
    fn native_e380d42038419c12(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e380d42038419c12"
        );
        std::hint::black_box(result)
    }
    fn setup_native_45b99c964a63094d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_45B99C964A63094D,
        GROUP_NAME,
        "count_pcre_x_0_9a_za_45b99c964a63094d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_45b99c964a63094d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_45b99c964a63094d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_45b99c964a63094d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_45b99c964a63094d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_45b99c964a63094d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_45b99c964a63094d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_45b99c964a63094d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_45b99c964a63094d)]
    #[bench::space_run(args = (8usize), setup = setup_native_45b99c964a63094d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_45b99c964a63094d)]
    #[bench::alternating(args = (10usize), setup = setup_native_45b99c964a63094d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_45b99c964a63094d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_45b99c964a63094d)]
    fn native_45b99c964a63094d(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_45b99c964a63094d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4986fe7db008ea80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4986FE7DB008EA80,
        GROUP_NAME,
        "count_pcre_i_run_quit_s_4986fe7db008ea80"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4986fe7db008ea80)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4986fe7db008ea80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4986fe7db008ea80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4986fe7db008ea80)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4986fe7db008ea80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4986fe7db008ea80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4986fe7db008ea80)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4986fe7db008ea80)]
    #[bench::space_run(args = (8usize), setup = setup_native_4986fe7db008ea80)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4986fe7db008ea80)]
    #[bench::alternating(args = (10usize), setup = setup_native_4986fe7db008ea80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4986fe7db008ea80)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4986fe7db008ea80)]
    fn native_4986fe7db008ea80(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4986fe7db008ea80"
        );
        std::hint::black_box(result)
    }
    fn setup_native_22399b1b3bd60950(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_22399B1B3BD60950,
        GROUP_NAME,
        "count_pcre_i_quit_s_data_22399b1b3bd60950"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_22399b1b3bd60950)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_22399b1b3bd60950)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_22399b1b3bd60950)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_22399b1b3bd60950)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_22399b1b3bd60950)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_22399b1b3bd60950)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_22399b1b3bd60950)]
    #[bench::zero_run(args = (7usize), setup = setup_native_22399b1b3bd60950)]
    #[bench::space_run(args = (8usize), setup = setup_native_22399b1b3bd60950)]
    #[bench::newline_run(args = (9usize), setup = setup_native_22399b1b3bd60950)]
    #[bench::alternating(args = (10usize), setup = setup_native_22399b1b3bd60950)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_22399b1b3bd60950)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_22399b1b3bd60950)]
    fn native_22399b1b3bd60950(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_22399b1b3bd60950"
        );
        std::hint::black_box(result)
    }
    fn setup_native_17d75a99903ff451(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_17D75A99903FF451,
        GROUP_NAME,
        "count_pcre_i_quit_s_data_17d75a99903ff451"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_17d75a99903ff451)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_17d75a99903ff451)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_17d75a99903ff451)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_17d75a99903ff451)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_17d75a99903ff451)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_17d75a99903ff451)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_17d75a99903ff451)]
    #[bench::zero_run(args = (7usize), setup = setup_native_17d75a99903ff451)]
    #[bench::space_run(args = (8usize), setup = setup_native_17d75a99903ff451)]
    #[bench::newline_run(args = (9usize), setup = setup_native_17d75a99903ff451)]
    #[bench::alternating(args = (10usize), setup = setup_native_17d75a99903ff451)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_17d75a99903ff451)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_17d75a99903ff451)]
    fn native_17d75a99903ff451(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_17d75a99903ff451"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b735ef78f691fd30(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B735EF78F691FD30,
        GROUP_NAME,
        "count_pcre_x_a_z_0_b735ef78f691fd30"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b735ef78f691fd30)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b735ef78f691fd30)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b735ef78f691fd30)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b735ef78f691fd30)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b735ef78f691fd30)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b735ef78f691fd30)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b735ef78f691fd30)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b735ef78f691fd30)]
    #[bench::space_run(args = (8usize), setup = setup_native_b735ef78f691fd30)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b735ef78f691fd30)]
    #[bench::alternating(args = (10usize), setup = setup_native_b735ef78f691fd30)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b735ef78f691fd30)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b735ef78f691fd30)]
    fn native_b735ef78f691fd30(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b735ef78f691fd30"
        );
        std::hint::black_box(result)
    }
    fn setup_native_31f2eb4b68a8cef2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_31F2EB4B68A8CEF2,
        GROUP_NAME,
        "count_pcre_x_b_a_za_31f2eb4b68a8cef2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_31f2eb4b68a8cef2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_31f2eb4b68a8cef2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_31f2eb4b68a8cef2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_31f2eb4b68a8cef2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_31f2eb4b68a8cef2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_31f2eb4b68a8cef2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_31f2eb4b68a8cef2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_31f2eb4b68a8cef2)]
    #[bench::space_run(args = (8usize), setup = setup_native_31f2eb4b68a8cef2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_31f2eb4b68a8cef2)]
    #[bench::alternating(args = (10usize), setup = setup_native_31f2eb4b68a8cef2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_31f2eb4b68a8cef2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_31f2eb4b68a8cef2)]
    fn native_31f2eb4b68a8cef2(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_31f2eb4b68a8cef2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6fd06fc25b9ee5e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6FD06FC25B9EE5E2,
        GROUP_NAME,
        "count_pcre_x_b_a_z_6fd06fc25b9ee5e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6fd06fc25b9ee5e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6fd06fc25b9ee5e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6fd06fc25b9ee5e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6fd06fc25b9ee5e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6fd06fc25b9ee5e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6fd06fc25b9ee5e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6fd06fc25b9ee5e2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6fd06fc25b9ee5e2)]
    #[bench::space_run(args = (8usize), setup = setup_native_6fd06fc25b9ee5e2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6fd06fc25b9ee5e2)]
    #[bench::alternating(args = (10usize), setup = setup_native_6fd06fc25b9ee5e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6fd06fc25b9ee5e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6fd06fc25b9ee5e2)]
    fn native_6fd06fc25b9ee5e2(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6fd06fc25b9ee5e2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9f80f6babb46ab22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9F80F6BABB46AB22,
        GROUP_NAME,
        "count_pcre_x_b_a_z_9f80f6babb46ab22"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9f80f6babb46ab22)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9f80f6babb46ab22)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9f80f6babb46ab22)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9f80f6babb46ab22)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9f80f6babb46ab22)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9f80f6babb46ab22)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9f80f6babb46ab22)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9f80f6babb46ab22)]
    #[bench::space_run(args = (8usize), setup = setup_native_9f80f6babb46ab22)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9f80f6babb46ab22)]
    #[bench::alternating(args = (10usize), setup = setup_native_9f80f6babb46ab22)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9f80f6babb46ab22)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9f80f6babb46ab22)]
    fn native_9f80f6babb46ab22(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9f80f6babb46ab22"
        );
        std::hint::black_box(result)
    }
    fn setup_native_27ab210db93aea80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_27AB210DB93AEA80,
        GROUP_NAME,
        "count_pcre_x_b_0_9a_27ab210db93aea80"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_27ab210db93aea80)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_27ab210db93aea80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_27ab210db93aea80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_27ab210db93aea80)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_27ab210db93aea80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_27ab210db93aea80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_27ab210db93aea80)]
    #[bench::zero_run(args = (7usize), setup = setup_native_27ab210db93aea80)]
    #[bench::space_run(args = (8usize), setup = setup_native_27ab210db93aea80)]
    #[bench::newline_run(args = (9usize), setup = setup_native_27ab210db93aea80)]
    #[bench::alternating(args = (10usize), setup = setup_native_27ab210db93aea80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_27ab210db93aea80)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_27ab210db93aea80)]
    fn native_27ab210db93aea80(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_27ab210db93aea80"
        );
        std::hint::black_box(result)
    }
    fn setup_native_02c95d5683be7eec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_02C95D5683BE7EEC,
        GROUP_NAME,
        "count_pcre_x_b_and_0_02c95d5683be7eec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_02c95d5683be7eec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_02c95d5683be7eec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_02c95d5683be7eec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_02c95d5683be7eec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_02c95d5683be7eec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_02c95d5683be7eec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_02c95d5683be7eec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_02c95d5683be7eec)]
    #[bench::space_run(args = (8usize), setup = setup_native_02c95d5683be7eec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_02c95d5683be7eec)]
    #[bench::alternating(args = (10usize), setup = setup_native_02c95d5683be7eec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_02c95d5683be7eec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_02c95d5683be7eec)]
    fn native_02c95d5683be7eec(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_02c95d5683be7eec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_51b4ab40d1a49e44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_51B4AB40D1A49E44,
        GROUP_NAME,
        "count_pcre_i_b_d_1_51b4ab40d1a49e44"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_51b4ab40d1a49e44)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_51b4ab40d1a49e44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_51b4ab40d1a49e44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_51b4ab40d1a49e44)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_51b4ab40d1a49e44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_51b4ab40d1a49e44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_51b4ab40d1a49e44)]
    #[bench::zero_run(args = (7usize), setup = setup_native_51b4ab40d1a49e44)]
    #[bench::space_run(args = (8usize), setup = setup_native_51b4ab40d1a49e44)]
    #[bench::newline_run(args = (9usize), setup = setup_native_51b4ab40d1a49e44)]
    #[bench::alternating(args = (10usize), setup = setup_native_51b4ab40d1a49e44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_51b4ab40d1a49e44)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_51b4ab40d1a49e44)]
    fn native_51b4ab40d1a49e44(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_51b4ab40d1a49e44"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3654c50d64246a0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3654C50D64246A0D,
        GROUP_NAME,
        "count_pcre_0_9_eem_0_3654c50d64246a0d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3654c50d64246a0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3654c50d64246a0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3654c50d64246a0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3654c50d64246a0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3654c50d64246a0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3654c50d64246a0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3654c50d64246a0d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3654c50d64246a0d)]
    #[bench::space_run(args = (8usize), setup = setup_native_3654c50d64246a0d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3654c50d64246a0d)]
    #[bench::alternating(args = (10usize), setup = setup_native_3654c50d64246a0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3654c50d64246a0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3654c50d64246a0d)]
    fn native_3654c50d64246a0d(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3654c50d64246a0d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fc33e890c11b012c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FC33E890C11B012C,
        GROUP_NAME,
        "count_pcre_w_a_fa_f0_fc33e890c11b012c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fc33e890c11b012c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fc33e890c11b012c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fc33e890c11b012c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fc33e890c11b012c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fc33e890c11b012c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fc33e890c11b012c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fc33e890c11b012c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fc33e890c11b012c)]
    #[bench::space_run(args = (8usize), setup = setup_native_fc33e890c11b012c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fc33e890c11b012c)]
    #[bench::alternating(args = (10usize), setup = setup_native_fc33e890c11b012c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fc33e890c11b012c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fc33e890c11b012c)]
    fn native_fc33e890c11b012c(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fc33e890c11b012c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_394a34d838865f69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_394A34D838865F69,
        GROUP_NAME,
        "count_pcre_n_n_n_394a34d838865f69"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_394a34d838865f69)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_394a34d838865f69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_394a34d838865f69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_394a34d838865f69)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_394a34d838865f69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_394a34d838865f69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_394a34d838865f69)]
    #[bench::zero_run(args = (7usize), setup = setup_native_394a34d838865f69)]
    #[bench::space_run(args = (8usize), setup = setup_native_394a34d838865f69)]
    #[bench::newline_run(args = (9usize), setup = setup_native_394a34d838865f69)]
    #[bench::alternating(args = (10usize), setup = setup_native_394a34d838865f69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_394a34d838865f69)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_394a34d838865f69)]
    fn native_394a34d838865f69(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_394a34d838865f69"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1124600a0dca3cd5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1124600A0DCA3CD5,
        GROUP_NAME,
        "count_pcre_a_z_a_z_1124600a0dca3cd5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1124600a0dca3cd5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1124600a0dca3cd5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1124600a0dca3cd5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1124600a0dca3cd5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1124600a0dca3cd5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1124600a0dca3cd5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1124600a0dca3cd5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1124600a0dca3cd5)]
    #[bench::space_run(args = (8usize), setup = setup_native_1124600a0dca3cd5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1124600a0dca3cd5)]
    #[bench::alternating(args = (10usize), setup = setup_native_1124600a0dca3cd5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1124600a0dca3cd5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1124600a0dca3cd5)]
    fn native_1124600a0dca3cd5(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1124600a0dca3cd5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_82a69e6517d0dcfe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_82A69E6517D0DCFE,
        GROUP_NAME,
        "count_pcre_a_z_a_z_82a69e6517d0dcfe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_82a69e6517d0dcfe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_82a69e6517d0dcfe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_82a69e6517d0dcfe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_82a69e6517d0dcfe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_82a69e6517d0dcfe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_82a69e6517d0dcfe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_82a69e6517d0dcfe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_82a69e6517d0dcfe)]
    #[bench::space_run(args = (8usize), setup = setup_native_82a69e6517d0dcfe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_82a69e6517d0dcfe)]
    #[bench::alternating(args = (10usize), setup = setup_native_82a69e6517d0dcfe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_82a69e6517d0dcfe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_82a69e6517d0dcfe)]
    fn native_82a69e6517d0dcfe(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_82a69e6517d0dcfe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_576900f077d6e478(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_576900F077D6E478,
        GROUP_NAME,
        "count_pcre_if_else_s_576900f077d6e478"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_576900f077d6e478)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_576900f077d6e478)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_576900f077d6e478)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_576900f077d6e478)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_576900f077d6e478)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_576900f077d6e478)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_576900f077d6e478)]
    #[bench::zero_run(args = (7usize), setup = setup_native_576900f077d6e478)]
    #[bench::space_run(args = (8usize), setup = setup_native_576900f077d6e478)]
    #[bench::newline_run(args = (9usize), setup = setup_native_576900f077d6e478)]
    #[bench::alternating(args = (10usize), setup = setup_native_576900f077d6e478)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_576900f077d6e478)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_576900f077d6e478)]
    fn native_576900f077d6e478(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_576900f077d6e478"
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
                criterion::BenchmarkId::new(NATIVE_F2FBF8247BCD4E40.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f2fbf8247bcd4e40(regime);
                    bencher.iter(|| native_f2fbf8247bcd4e40(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_806088697D44CD0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_806088697d44cd0c(regime);
                    bencher.iter(|| native_806088697d44cd0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_92C34B029B85ACDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_92c34b029b85acdf(regime);
                    bencher.iter(|| native_92c34b029b85acdf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_68C3D5EB65A1EC99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_68c3d5eb65a1ec99(regime);
                    bencher.iter(|| native_68c3d5eb65a1ec99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1E690C4EAAFEC6CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1e690c4eaafec6cd(regime);
                    bencher.iter(|| native_1e690c4eaafec6cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A478A3CB1A91E66C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a478a3cb1a91e66c(regime);
                    bencher.iter(|| native_a478a3cb1a91e66c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5FA9E6D5879C8CAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5fa9e6d5879c8cab(regime);
                    bencher.iter(|| native_5fa9e6d5879c8cab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_86F61AB637B5DF05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_86f61ab637b5df05(regime);
                    bencher.iter(|| native_86f61ab637b5df05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_91920FF575EB8057.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_91920ff575eb8057(regime);
                    bencher.iter(|| native_91920ff575eb8057(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EEB33896ECAC2D6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eeb33896ecac2d6c(regime);
                    bencher.iter(|| native_eeb33896ecac2d6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2A326DACEC8B68DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2a326dacec8b68dd(regime);
                    bencher.iter(|| native_2a326dacec8b68dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2211CDC9ED852588.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2211cdc9ed852588(regime);
                    bencher.iter(|| native_2211cdc9ed852588(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BEE571613C7F26D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bee571613c7f26d1(regime);
                    bencher.iter(|| native_bee571613c7f26d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E380D42038419C12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e380d42038419c12(regime);
                    bencher.iter(|| native_e380d42038419c12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_45B99C964A63094D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_45b99c964a63094d(regime);
                    bencher.iter(|| native_45b99c964a63094d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4986FE7DB008EA80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4986fe7db008ea80(regime);
                    bencher.iter(|| native_4986fe7db008ea80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_22399B1B3BD60950.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_22399b1b3bd60950(regime);
                    bencher.iter(|| native_22399b1b3bd60950(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_17D75A99903FF451.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_17d75a99903ff451(regime);
                    bencher.iter(|| native_17d75a99903ff451(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B735EF78F691FD30.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b735ef78f691fd30(regime);
                    bencher.iter(|| native_b735ef78f691fd30(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_31F2EB4B68A8CEF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_31f2eb4b68a8cef2(regime);
                    bencher.iter(|| native_31f2eb4b68a8cef2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6FD06FC25B9EE5E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6fd06fc25b9ee5e2(regime);
                    bencher.iter(|| native_6fd06fc25b9ee5e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9F80F6BABB46AB22.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9f80f6babb46ab22(regime);
                    bencher.iter(|| native_9f80f6babb46ab22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_27AB210DB93AEA80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_27ab210db93aea80(regime);
                    bencher.iter(|| native_27ab210db93aea80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_02C95D5683BE7EEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_02c95d5683be7eec(regime);
                    bencher.iter(|| native_02c95d5683be7eec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_51B4AB40D1A49E44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_51b4ab40d1a49e44(regime);
                    bencher.iter(|| native_51b4ab40d1a49e44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3654C50D64246A0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3654c50d64246a0d(regime);
                    bencher.iter(|| native_3654c50d64246a0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FC33E890C11B012C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fc33e890c11b012c(regime);
                    bencher.iter(|| native_fc33e890c11b012c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_394A34D838865F69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_394a34d838865f69(regime);
                    bencher.iter(|| native_394a34d838865f69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1124600A0DCA3CD5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1124600a0dca3cd5(regime);
                    bencher.iter(|| native_1124600a0dca3cd5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_82A69E6517D0DCFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_82a69e6517d0dcfe(regime);
                    bencher.iter(|| native_82a69e6517d0dcfe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_576900F077D6E478.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_576900f077d6e478(regime);
                    bencher.iter(|| native_576900f077d6e478(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_F2FBF8247BCD4E40 , NATIVE_806088697D44CD0C , NATIVE_92C34B029B85ACDF , NATIVE_68C3D5EB65A1EC99 , NATIVE_1E690C4EAAFEC6CD , NATIVE_A478A3CB1A91E66C , NATIVE_5FA9E6D5879C8CAB , NATIVE_86F61AB637B5DF05 , NATIVE_91920FF575EB8057 , NATIVE_EEB33896ECAC2D6C , NATIVE_2A326DACEC8B68DD , NATIVE_2211CDC9ED852588 , NATIVE_BEE571613C7F26D1 , NATIVE_E380D42038419C12 , NATIVE_45B99C964A63094D , NATIVE_4986FE7DB008EA80 , NATIVE_22399B1B3BD60950 , NATIVE_17D75A99903FF451 , NATIVE_B735EF78F691FD30 , NATIVE_31F2EB4B68A8CEF2 , NATIVE_6FD06FC25B9EE5E2 , NATIVE_9F80F6BABB46AB22 , NATIVE_27AB210DB93AEA80 , NATIVE_02C95D5683BE7EEC , NATIVE_51B4AB40D1A49E44 , NATIVE_3654C50D64246A0D , NATIVE_FC33E890C11B012C , NATIVE_394A34D838865F69 , NATIVE_1124600A0DCA3CD5 , NATIVE_82A69E6517D0DCFE , NATIVE_576900F077D6E478] , } , } ,);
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
