//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_ascii_anchored_008";
regexity::regex!(
    Native0,
    "\\b(HINT|INFO|INFORMATION|Info|NOTICE|II)\\b|(?i)\\b(info|information)\\:",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "\\b(HINT|INFO|INFORMATION|Info|NOTICE|II)\\b|(?i)\\b(info|information)\\:",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "\\b(?:LGE[ \\-]LG\\-(?:AX|)|LGE |LGE?-LG|LGE?[ \\-]|LG[ /\\-]|lg[\\-])([A-Za-z0-9]+)\\b",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "\\b(?:LGE[ \\-]LG\\-(?:AX|)|LGE |LGE?-LG|LGE?[ \\-]|LG[ /\\-]|lg[\\-])([A-Za-z0-9]+)\\b",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\b(?:STORED|PERSISTENT)\\b", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\b(?:STORED|PERSISTENT)\\b", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\b(?:userconf|learn|net)\\b", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\b(?:userconf|learn|net)\\b", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "\\b(?:interactive|user input|user cancelled)\\b",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "\\b(?:interactive|user input|user cancelled)\\b",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "\\b(?:admin|administrator|elevat|UAC)\\b",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "\\b(?:admin|administrator|elevat|UAC)\\b",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "\\$((a)?sync\\$((n)?and|(n)or)\\$(array|plane))\\b",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "\\$((a)?sync\\$((n)?and|(n)or)\\$(array|plane))\\b",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "<(/?(?:title|textarea|style|xmp|iframe|noembed|noframes|script|plaintext)\\b)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "<(/?(?:title|textarea|style|xmp|iframe|noembed|noframes|script|plaintext)\\b)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "\\$(f(open|close)|readmem(b|h)|timeformat|printtimescale|stop|finish|(s|real)?time|realtobits|bitstoreal|rtoi|itor|(f)?(display|write(h|b)))\\b",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "\\$(f(open|close)|readmem(b|h)|timeformat|printtimescale|stop|finish|(s|real)?time|realtobits|bitstoreal|rtoi|itor|(f)?(display|write(h|b)))\\b",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "\\$(random|dist_(chi_square|erlang|exponential|normal|poisson|t|uniform))\\b",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "\\$(random|dist_(chi_square|erlang|exponential|normal|poisson|t|uniform))\\b",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\.(gif|jpe?g|png|css|js|ico)$", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\.(gif|jpe?g|png|css|js|ico)$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\.(haml|vue)$", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\.(haml|vue)$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "quick-search-(posttype|taxonomy)-([a-zA-Z0-9_-]*\\b)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "quick-search-(posttype|taxonomy)-([a-zA-Z0-9_-]*\\b)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "rubygems/(custom|core_ext/kernel)_require\\.rb$",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "rubygems/(custom|core_ext/kernel)_require\\.rb$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "_(evolution|rate|percentage)(_|$)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "_(evolution|rate|percentage)(_|$)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\.(yaml|yml|json)\\z", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\.(yaml|yml|json)\\z", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\.(php|ini|conf)$", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\.(php|ini|conf)$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "-(gcm|ccm|poly1305)$", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "-(gcm|ccm|poly1305)$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "-(?<designation>alpha|beta|rc|release-candidate)$",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "-(?<designation>alpha|beta|rc|release-candidate)$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\.(jpg|jpeg|gif|png)$", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\.(jpg|jpeg|gif|png)$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\.(jpg|jpe|jpeg|gif|png|ico)$", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\.(jpg|jpe|jpeg|gif|png|ico)$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\\.(js|css|less|ico|png|svg|jpeg)$",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\.(js|css|less|ico|png|svg|jpeg)$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    " \\A [*]? STD (?: IN|OUT|ERR ) \\z ",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    " \\A [*]? STD (?: IN|OUT|ERR ) \\z ",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, " \\A (?: print f? | say ) \\z ", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, " \\A (?: print f? | say ) \\z ", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "/sinatra(/(base|main|show_exceptions))?\\.rb$",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "/sinatra(/(base|main|show_exceptions))?\\.rb$",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\.(sql\\.)?(tar\\.gz|t?gz)$", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\.(sql\\.)?(tar\\.gz|t?gz)$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "; ?(KFOT|Kindle Fire) Build\\b", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "; ?(KFOT|Kindle Fire) Build\\b", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "; ?(KFOTE|Amazon Kindle Fire2) Build\\b",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "; ?(KFOTE|Amazon Kindle Fire2) Build\\b",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, " (?: \\A | \\b b ) lib \\b ", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, " (?: \\A | \\b b ) lib \\b ", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "/rss(?:/?$|\\?)", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "/rss(?:/?$|\\?)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, " (?: \\A | : ) utf8 \\b ", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, " (?: \\A | : ) utf8 \\b ", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    " [.] (?: PL | p[lm] | psgi | t ) \\z",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    " [.] (?: PL | p[lm] | psgi | t ) \\z",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 7632usize,
        id: "58a6b8c13c802849",
        pattern: "\\b(HINT|INFO|INFORMATION|Info|NOTICE|II)\\b|(?i)\\b(info|information)\\:",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/TerosTechnology/vscode-terosHDL/blob/504877a59819644f9c7ae204fbe88cc5854951e5/syntaxes/log.tmLanguage.json",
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
        index: 7596usize,
        id: "d2ced92fe5124e85",
        pattern: "\\b(?:LGE[ \\-]LG\\-(?:AX|)|LGE |LGE?-LG|LGE?[ \\-]|LG[ /\\-]|lg[\\-])([A-Za-z0-9]+)\\b",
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
        index: 7599usize,
        id: "c2fe70baaeafa7b9",
        pattern: "\\b(?:STORED|PERSISTENT)\\b",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/connection_adapters/mysql/schema_dumper.rb",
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
        index: 7613usize,
        id: "d898324765cc4c49",
        pattern: "\\b(?:userconf|learn|net)\\b",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/masses/rule-qa/list-bad-rules",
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
        index: 7608usize,
        id: "e4b145ca1c4b5cd6",
        pattern: "\\b(?:interactive|user input|user cancelled)\\b",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/bundle/extensions/winget.rb",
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
        index: 7603usize,
        id: "bd760f9cf540dfe3",
        pattern: "\\b(?:admin|administrator|elevat|UAC)\\b",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/bundle/extensions/winget.rb",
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
        index: 6243usize,
        id: "379a7f5d1b47f014",
        pattern: "\\$((a)?sync\\$((n)?and|(n)or)\\$(array|plane))\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/Digital-EDA/Digital-IDE/blob/a2ac69c5c589929ca92d5b50a6f3c44535a394bb/syntaxes/vvp.tmLanguage.json",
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
        index: 4244usize,
        id: "da7013e212444503",
        pattern: "<(/?(?:title|textarea|style|xmp|iframe|noembed|noframes|script|plaintext)\\b)",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Markdown/ParsedownGravTrait.php",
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
        index: 6263usize,
        id: "cd279cb5a06efc29",
        pattern: "\\$(f(open|close)|readmem(b|h)|timeformat|printtimescale|stop|finish|(s|real)?time|realtobits|bitstoreal|rtoi|itor|(f)?(display|write(h|b)))\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/Digital-EDA/Digital-IDE/blob/a2ac69c5c589929ca92d5b50a6f3c44535a394bb/syntaxes/vvp.tmLanguage.json",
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
        index: 6264usize,
        id: "b41d77767533f7ff",
        pattern: "\\$(random|dist_(chi_square|erlang|exponential|normal|poisson|t|uniform))\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/Digital-EDA/Digital-IDE/blob/a2ac69c5c589929ca92d5b50a6f3c44535a394bb/syntaxes/vvp.tmLanguage.json",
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
        index: 6644usize,
        id: "111a65624390f8f9",
        pattern: "\\.(gif|jpe?g|png|css|js|ico)$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Dispatcher.php",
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
        index: 6645usize,
        id: "46366cff260ce9f6",
        pattern: "\\.(haml|vue)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/tooling/danger/settings_sections.rb",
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
        index: 13681usize,
        id: "ca0118590cee2eae",
        pattern: "quick-search-(posttype|taxonomy)-([a-zA-Z0-9_-]*\\b)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/includes/nav-menu.php",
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
        index: 13711usize,
        id: "61c00da8d71509ff",
        pattern: "rubygems/(custom|core_ext/kernel)_require\\.rb$",
        engine: "Ruby Onigmo",
        url: "https://github.com/sinatra/sinatra/blob/cb22afd7902b566b6eaba6c4ea89739494a65d12/lib/sinatra/base.rb",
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
        index: 12981usize,
        id: "a90c5c9dc754a920",
        pattern: "_(evolution|rate|percentage)(_|$)",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Plugin/Report.php",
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
        index: 6661usize,
        id: "65347e97651d683f",
        pattern: "\\.(yaml|yml|json)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/file_detector.rb",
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
        index: 6656usize,
        id: "6744d03efa1d1734",
        pattern: "\\.(php|ini|conf)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail_sendmail.php",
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
        index: 3308usize,
        id: "b454d67654d12364",
        pattern: "-(gcm|ccm|poly1305)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube.php",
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
        index: 3296usize,
        id: "3d84b5c1f9a54d7d",
        pattern: "-(?<designation>alpha|beta|rc|release-candidate)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/cask/audit.rb",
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
        index: 6647usize,
        id: "754f1e2ccb1aeec2",
        pattern: "\\.(jpg|jpeg|gif|png)$",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Image_lib.php",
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
        index: 6648usize,
        id: "dafe3d2723c1d5b8",
        pattern: "\\.(jpg|jpe|jpeg|gif|png|ico)$",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/View/Helper/FormHelper.php",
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
        index: 6649usize,
        id: "e81c5f58cf36c1b1",
        pattern: "\\.(js|css|less|ico|png|svg|jpeg)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail_output_html.php",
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
        index: 184usize,
        id: "26da861b8bae6eaa",
        pattern: " \\A [*]? STD (?: IN|OUT|ERR ) \\z ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/InputOutput/RequireBriefOpen.pm",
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
        index: 178usize,
        id: "b3801aa8a0b480a3",
        pattern: " \\A (?: print f? | say ) \\z ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/InputOutput/RequireBracedFileHandleWithPrint.pm",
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
        index: 3652usize,
        id: "559aef8d275d2378",
        pattern: "/sinatra(/(base|main|show_exceptions))?\\.rb$",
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
        index: 6659usize,
        id: "4cf1bd79e153cca2",
        pattern: "\\.(sql\\.)?(tar\\.gz|t?gz)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/script/discourse",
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
        index: 3757usize,
        id: "17c2c13532bba30d",
        pattern: "; ?(KFOT|Kindle Fire) Build\\b",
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
        index: 3756usize,
        id: "8af9797ca30db87e",
        pattern: "; ?(KFOTE|Amazon Kindle Fire2) Build\\b",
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
        index: 106usize,
        id: "c85fa80b3029bbe7",
        pattern: " (?: \\A | \\b b ) lib \\b ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/PolicyFactory.pm",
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
        index: 3650usize,
        id: "0245270409aec0b3",
        pattern: "/rss(?:/?$|\\?)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/livecheck/strategy/sourceforge.rb",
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
        index: 104usize,
        id: "a5564038000e35ff",
        pattern: " (?: \\A | : ) utf8 \\b ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/InputOutput/RequireEncodingWithUTF8Layer.pm",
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
        index: 155usize,
        id: "9ce11e6f85bee441",
        pattern: " [.] (?: PL | p[lm] | psgi | t ) \\z",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Utils.pm",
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
    fn setup_native_58a6b8c13c802849(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_58A6B8C13C802849,
        GROUP_NAME,
        "count_pcre_b_hint_info_information_58a6b8c13c802849"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_58a6b8c13c802849)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_58a6b8c13c802849)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_58a6b8c13c802849)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_58a6b8c13c802849)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_58a6b8c13c802849)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_58a6b8c13c802849)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_58a6b8c13c802849)]
    #[bench::zero_run(args = (7usize), setup = setup_native_58a6b8c13c802849)]
    #[bench::space_run(args = (8usize), setup = setup_native_58a6b8c13c802849)]
    #[bench::newline_run(args = (9usize), setup = setup_native_58a6b8c13c802849)]
    #[bench::alternating(args = (10usize), setup = setup_native_58a6b8c13c802849)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_58a6b8c13c802849)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_58a6b8c13c802849)]
    fn native_58a6b8c13c802849(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_58a6b8c13c802849"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_58a6b8c13c802849(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_58A6B8C13C802849,
        GROUP_NAME,
        "count_rust_b_hint_info_information_58a6b8c13c802849"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_58a6b8c13c802849)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_58a6b8c13c802849)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_58a6b8c13c802849)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_58a6b8c13c802849)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_58a6b8c13c802849)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_58a6b8c13c802849)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_58a6b8c13c802849)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_58a6b8c13c802849)]
    #[bench::space_run(args = (8usize), setup = setup_rust_58a6b8c13c802849)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_58a6b8c13c802849)]
    #[bench::alternating(args = (10usize), setup = setup_rust_58a6b8c13c802849)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_58a6b8c13c802849)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_58a6b8c13c802849)]
    fn rust_58a6b8c13c802849(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_58a6b8c13c802849"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_58a6b8c13c802849(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_58A6B8C13C802849,
        GROUP_NAME,
        "count_rust_b_hint_info_information_58a6b8c13c802849"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_58a6b8c13c802849)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_58a6b8c13c802849)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_58a6b8c13c802849)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_58a6b8c13c802849)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_58a6b8c13c802849)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_58a6b8c13c802849)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_58a6b8c13c802849)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_58a6b8c13c802849)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_58a6b8c13c802849)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_58a6b8c13c802849)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_58a6b8c13c802849)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_58a6b8c13c802849)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_58a6b8c13c802849)]
    fn reference_58a6b8c13c802849(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_58a6b8c13c802849"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d2ced92fe5124e85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D2CED92FE5124E85,
        GROUP_NAME,
        "count_rust_b_lge_lg_ax_d2ced92fe5124e85"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d2ced92fe5124e85)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d2ced92fe5124e85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d2ced92fe5124e85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d2ced92fe5124e85)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d2ced92fe5124e85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d2ced92fe5124e85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d2ced92fe5124e85)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d2ced92fe5124e85)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d2ced92fe5124e85)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d2ced92fe5124e85)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d2ced92fe5124e85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d2ced92fe5124e85)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d2ced92fe5124e85)]
    fn rust_d2ced92fe5124e85(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d2ced92fe5124e85"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d2ced92fe5124e85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D2CED92FE5124E85,
        GROUP_NAME,
        "count_rust_b_lge_lg_ax_d2ced92fe5124e85"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d2ced92fe5124e85)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d2ced92fe5124e85)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d2ced92fe5124e85)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d2ced92fe5124e85)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d2ced92fe5124e85)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d2ced92fe5124e85)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d2ced92fe5124e85)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d2ced92fe5124e85)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d2ced92fe5124e85)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d2ced92fe5124e85)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d2ced92fe5124e85)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d2ced92fe5124e85)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d2ced92fe5124e85)]
    fn reference_d2ced92fe5124e85(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d2ced92fe5124e85"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2fe70baaeafa7b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C2FE70BAAEAFA7B9,
        GROUP_NAME,
        "count_rust_b_stored_persistent_b_c2fe70baaeafa7b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c2fe70baaeafa7b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2fe70baaeafa7b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2fe70baaeafa7b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2fe70baaeafa7b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2fe70baaeafa7b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2fe70baaeafa7b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2fe70baaeafa7b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2fe70baaeafa7b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2fe70baaeafa7b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2fe70baaeafa7b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2fe70baaeafa7b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2fe70baaeafa7b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2fe70baaeafa7b9)]
    fn rust_c2fe70baaeafa7b9(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2fe70baaeafa7b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2fe70baaeafa7b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2FE70BAAEAFA7B9,
        GROUP_NAME,
        "count_rust_b_stored_persistent_b_c2fe70baaeafa7b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2fe70baaeafa7b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2fe70baaeafa7b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2fe70baaeafa7b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2fe70baaeafa7b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2fe70baaeafa7b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2fe70baaeafa7b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2fe70baaeafa7b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2fe70baaeafa7b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2fe70baaeafa7b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2fe70baaeafa7b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2fe70baaeafa7b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2fe70baaeafa7b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2fe70baaeafa7b9)]
    fn reference_c2fe70baaeafa7b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2fe70baaeafa7b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d898324765cc4c49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D898324765CC4C49,
        GROUP_NAME,
        "count_rust_b_userconf_learn_net_d898324765cc4c49"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d898324765cc4c49)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d898324765cc4c49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d898324765cc4c49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d898324765cc4c49)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d898324765cc4c49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d898324765cc4c49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d898324765cc4c49)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d898324765cc4c49)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d898324765cc4c49)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d898324765cc4c49)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d898324765cc4c49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d898324765cc4c49)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d898324765cc4c49)]
    fn rust_d898324765cc4c49(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d898324765cc4c49"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d898324765cc4c49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D898324765CC4C49,
        GROUP_NAME,
        "count_rust_b_userconf_learn_net_d898324765cc4c49"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d898324765cc4c49)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d898324765cc4c49)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d898324765cc4c49)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d898324765cc4c49)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d898324765cc4c49)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d898324765cc4c49)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d898324765cc4c49)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d898324765cc4c49)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d898324765cc4c49)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d898324765cc4c49)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d898324765cc4c49)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d898324765cc4c49)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d898324765cc4c49)]
    fn reference_d898324765cc4c49(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d898324765cc4c49"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4b145ca1c4b5cd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E4B145CA1C4B5CD6,
        GROUP_NAME,
        "count_rust_b_interactive_user_input_e4b145ca1c4b5cd6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e4b145ca1c4b5cd6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4b145ca1c4b5cd6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4b145ca1c4b5cd6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4b145ca1c4b5cd6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4b145ca1c4b5cd6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4b145ca1c4b5cd6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4b145ca1c4b5cd6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4b145ca1c4b5cd6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4b145ca1c4b5cd6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4b145ca1c4b5cd6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4b145ca1c4b5cd6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4b145ca1c4b5cd6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4b145ca1c4b5cd6)]
    fn rust_e4b145ca1c4b5cd6(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4b145ca1c4b5cd6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4b145ca1c4b5cd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4B145CA1C4B5CD6,
        GROUP_NAME,
        "count_rust_b_interactive_user_input_e4b145ca1c4b5cd6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4b145ca1c4b5cd6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4b145ca1c4b5cd6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4b145ca1c4b5cd6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4b145ca1c4b5cd6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4b145ca1c4b5cd6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4b145ca1c4b5cd6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4b145ca1c4b5cd6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4b145ca1c4b5cd6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4b145ca1c4b5cd6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4b145ca1c4b5cd6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4b145ca1c4b5cd6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4b145ca1c4b5cd6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4b145ca1c4b5cd6)]
    fn reference_e4b145ca1c4b5cd6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4b145ca1c4b5cd6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd760f9cf540dfe3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD760F9CF540DFE3,
        GROUP_NAME,
        "count_rust_b_admin_administrator_elevat_bd760f9cf540dfe3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd760f9cf540dfe3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd760f9cf540dfe3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd760f9cf540dfe3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd760f9cf540dfe3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd760f9cf540dfe3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd760f9cf540dfe3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd760f9cf540dfe3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd760f9cf540dfe3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd760f9cf540dfe3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd760f9cf540dfe3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd760f9cf540dfe3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd760f9cf540dfe3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd760f9cf540dfe3)]
    fn rust_bd760f9cf540dfe3(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd760f9cf540dfe3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd760f9cf540dfe3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD760F9CF540DFE3,
        GROUP_NAME,
        "count_rust_b_admin_administrator_elevat_bd760f9cf540dfe3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd760f9cf540dfe3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd760f9cf540dfe3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd760f9cf540dfe3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd760f9cf540dfe3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd760f9cf540dfe3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd760f9cf540dfe3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd760f9cf540dfe3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd760f9cf540dfe3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd760f9cf540dfe3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd760f9cf540dfe3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd760f9cf540dfe3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd760f9cf540dfe3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd760f9cf540dfe3)]
    fn reference_bd760f9cf540dfe3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd760f9cf540dfe3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_379a7f5d1b47f014(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_379A7F5D1B47F014,
        GROUP_NAME,
        "count_pcre_a_sync_n_and_379a7f5d1b47f014"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_379a7f5d1b47f014)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_379a7f5d1b47f014)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_379a7f5d1b47f014)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_379a7f5d1b47f014)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_379a7f5d1b47f014)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_379a7f5d1b47f014)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_379a7f5d1b47f014)]
    #[bench::zero_run(args = (7usize), setup = setup_native_379a7f5d1b47f014)]
    #[bench::space_run(args = (8usize), setup = setup_native_379a7f5d1b47f014)]
    #[bench::newline_run(args = (9usize), setup = setup_native_379a7f5d1b47f014)]
    #[bench::alternating(args = (10usize), setup = setup_native_379a7f5d1b47f014)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_379a7f5d1b47f014)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_379a7f5d1b47f014)]
    fn native_379a7f5d1b47f014(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_379a7f5d1b47f014"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_379a7f5d1b47f014(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_379A7F5D1B47F014,
        GROUP_NAME,
        "count_rust_a_sync_n_and_379a7f5d1b47f014"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_379a7f5d1b47f014)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_379a7f5d1b47f014)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_379a7f5d1b47f014)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_379a7f5d1b47f014)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_379a7f5d1b47f014)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_379a7f5d1b47f014)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_379a7f5d1b47f014)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_379a7f5d1b47f014)]
    #[bench::space_run(args = (8usize), setup = setup_rust_379a7f5d1b47f014)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_379a7f5d1b47f014)]
    #[bench::alternating(args = (10usize), setup = setup_rust_379a7f5d1b47f014)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_379a7f5d1b47f014)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_379a7f5d1b47f014)]
    fn rust_379a7f5d1b47f014(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_379a7f5d1b47f014"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_379a7f5d1b47f014(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_379A7F5D1B47F014,
        GROUP_NAME,
        "count_rust_a_sync_n_and_379a7f5d1b47f014"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_379a7f5d1b47f014)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_379a7f5d1b47f014)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_379a7f5d1b47f014)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_379a7f5d1b47f014)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_379a7f5d1b47f014)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_379a7f5d1b47f014)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_379a7f5d1b47f014)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_379a7f5d1b47f014)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_379a7f5d1b47f014)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_379a7f5d1b47f014)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_379a7f5d1b47f014)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_379a7f5d1b47f014)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_379a7f5d1b47f014)]
    fn reference_379a7f5d1b47f014(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_379a7f5d1b47f014"
        );
        std::hint::black_box(result)
    }
    fn setup_native_da7013e212444503(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DA7013E212444503,
        GROUP_NAME,
        "count_pcre_title_textarea_style_xmp_da7013e212444503"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_da7013e212444503)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_da7013e212444503)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_da7013e212444503)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_da7013e212444503)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_da7013e212444503)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_da7013e212444503)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_da7013e212444503)]
    #[bench::zero_run(args = (7usize), setup = setup_native_da7013e212444503)]
    #[bench::space_run(args = (8usize), setup = setup_native_da7013e212444503)]
    #[bench::newline_run(args = (9usize), setup = setup_native_da7013e212444503)]
    #[bench::alternating(args = (10usize), setup = setup_native_da7013e212444503)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_da7013e212444503)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_da7013e212444503)]
    fn native_da7013e212444503(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_da7013e212444503"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da7013e212444503(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DA7013E212444503,
        GROUP_NAME,
        "count_rust_title_textarea_style_xmp_da7013e212444503"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_da7013e212444503)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da7013e212444503)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da7013e212444503)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da7013e212444503)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da7013e212444503)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da7013e212444503)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da7013e212444503)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da7013e212444503)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da7013e212444503)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da7013e212444503)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da7013e212444503)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da7013e212444503)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da7013e212444503)]
    fn rust_da7013e212444503(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da7013e212444503"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da7013e212444503(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA7013E212444503,
        GROUP_NAME,
        "count_rust_title_textarea_style_xmp_da7013e212444503"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da7013e212444503)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da7013e212444503)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da7013e212444503)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da7013e212444503)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da7013e212444503)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da7013e212444503)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da7013e212444503)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da7013e212444503)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da7013e212444503)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da7013e212444503)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da7013e212444503)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da7013e212444503)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da7013e212444503)]
    fn reference_da7013e212444503(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da7013e212444503"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cd279cb5a06efc29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CD279CB5A06EFC29,
        GROUP_NAME,
        "count_pcre_f_open_close_readmem_cd279cb5a06efc29"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cd279cb5a06efc29)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cd279cb5a06efc29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cd279cb5a06efc29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cd279cb5a06efc29)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cd279cb5a06efc29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cd279cb5a06efc29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cd279cb5a06efc29)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cd279cb5a06efc29)]
    #[bench::space_run(args = (8usize), setup = setup_native_cd279cb5a06efc29)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cd279cb5a06efc29)]
    #[bench::alternating(args = (10usize), setup = setup_native_cd279cb5a06efc29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cd279cb5a06efc29)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cd279cb5a06efc29)]
    fn native_cd279cb5a06efc29(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cd279cb5a06efc29"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd279cb5a06efc29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CD279CB5A06EFC29,
        GROUP_NAME,
        "count_rust_f_open_close_readmem_cd279cb5a06efc29"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cd279cb5a06efc29)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd279cb5a06efc29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd279cb5a06efc29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd279cb5a06efc29)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd279cb5a06efc29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd279cb5a06efc29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd279cb5a06efc29)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd279cb5a06efc29)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd279cb5a06efc29)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd279cb5a06efc29)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd279cb5a06efc29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd279cb5a06efc29)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd279cb5a06efc29)]
    fn rust_cd279cb5a06efc29(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd279cb5a06efc29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd279cb5a06efc29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD279CB5A06EFC29,
        GROUP_NAME,
        "count_rust_f_open_close_readmem_cd279cb5a06efc29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd279cb5a06efc29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd279cb5a06efc29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd279cb5a06efc29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd279cb5a06efc29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd279cb5a06efc29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd279cb5a06efc29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd279cb5a06efc29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd279cb5a06efc29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd279cb5a06efc29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd279cb5a06efc29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd279cb5a06efc29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd279cb5a06efc29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd279cb5a06efc29)]
    fn reference_cd279cb5a06efc29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd279cb5a06efc29"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b41d77767533f7ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B41D77767533F7FF,
        GROUP_NAME,
        "count_pcre_random_dist_chi_square_b41d77767533f7ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b41d77767533f7ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b41d77767533f7ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b41d77767533f7ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b41d77767533f7ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b41d77767533f7ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b41d77767533f7ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b41d77767533f7ff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b41d77767533f7ff)]
    #[bench::space_run(args = (8usize), setup = setup_native_b41d77767533f7ff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b41d77767533f7ff)]
    #[bench::alternating(args = (10usize), setup = setup_native_b41d77767533f7ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b41d77767533f7ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b41d77767533f7ff)]
    fn native_b41d77767533f7ff(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b41d77767533f7ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b41d77767533f7ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B41D77767533F7FF,
        GROUP_NAME,
        "count_rust_random_dist_chi_square_b41d77767533f7ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b41d77767533f7ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b41d77767533f7ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b41d77767533f7ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b41d77767533f7ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b41d77767533f7ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b41d77767533f7ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b41d77767533f7ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b41d77767533f7ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b41d77767533f7ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b41d77767533f7ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b41d77767533f7ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b41d77767533f7ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b41d77767533f7ff)]
    fn rust_b41d77767533f7ff(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b41d77767533f7ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b41d77767533f7ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B41D77767533F7FF,
        GROUP_NAME,
        "count_rust_random_dist_chi_square_b41d77767533f7ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b41d77767533f7ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b41d77767533f7ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b41d77767533f7ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b41d77767533f7ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b41d77767533f7ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b41d77767533f7ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b41d77767533f7ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b41d77767533f7ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b41d77767533f7ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b41d77767533f7ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b41d77767533f7ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b41d77767533f7ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b41d77767533f7ff)]
    fn reference_b41d77767533f7ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b41d77767533f7ff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_111a65624390f8f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_111A65624390F8F9,
        GROUP_NAME,
        "count_pcre_gif_jpe_g_png_111a65624390f8f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_111a65624390f8f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_111a65624390f8f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_111a65624390f8f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_111a65624390f8f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_111a65624390f8f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_111a65624390f8f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_111a65624390f8f9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_111a65624390f8f9)]
    #[bench::space_run(args = (8usize), setup = setup_native_111a65624390f8f9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_111a65624390f8f9)]
    #[bench::alternating(args = (10usize), setup = setup_native_111a65624390f8f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_111a65624390f8f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_111a65624390f8f9)]
    fn native_111a65624390f8f9(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_111a65624390f8f9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_111a65624390f8f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_111A65624390F8F9,
        GROUP_NAME,
        "count_rust_gif_jpe_g_png_111a65624390f8f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_111a65624390f8f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_111a65624390f8f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_111a65624390f8f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_111a65624390f8f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_111a65624390f8f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_111a65624390f8f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_111a65624390f8f9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_111a65624390f8f9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_111a65624390f8f9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_111a65624390f8f9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_111a65624390f8f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_111a65624390f8f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_111a65624390f8f9)]
    fn rust_111a65624390f8f9(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_111a65624390f8f9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_111a65624390f8f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_111A65624390F8F9,
        GROUP_NAME,
        "count_rust_gif_jpe_g_png_111a65624390f8f9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_111a65624390f8f9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_111a65624390f8f9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_111a65624390f8f9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_111a65624390f8f9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_111a65624390f8f9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_111a65624390f8f9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_111a65624390f8f9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_111a65624390f8f9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_111a65624390f8f9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_111a65624390f8f9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_111a65624390f8f9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_111a65624390f8f9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_111a65624390f8f9)]
    fn reference_111a65624390f8f9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_111a65624390f8f9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_46366cff260ce9f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_46366CFF260CE9F6,
        GROUP_NAME,
        "count_pcre_haml_vue_46366cff260ce9f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_46366cff260ce9f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_46366cff260ce9f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_46366cff260ce9f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_46366cff260ce9f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_46366cff260ce9f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_46366cff260ce9f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_46366cff260ce9f6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_46366cff260ce9f6)]
    #[bench::space_run(args = (8usize), setup = setup_native_46366cff260ce9f6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_46366cff260ce9f6)]
    #[bench::alternating(args = (10usize), setup = setup_native_46366cff260ce9f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_46366cff260ce9f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_46366cff260ce9f6)]
    fn native_46366cff260ce9f6(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_46366cff260ce9f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_46366cff260ce9f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_46366CFF260CE9F6,
        GROUP_NAME,
        "count_rust_haml_vue_46366cff260ce9f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_46366cff260ce9f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46366cff260ce9f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46366cff260ce9f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46366cff260ce9f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46366cff260ce9f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46366cff260ce9f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46366cff260ce9f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46366cff260ce9f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46366cff260ce9f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46366cff260ce9f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46366cff260ce9f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46366cff260ce9f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46366cff260ce9f6)]
    fn rust_46366cff260ce9f6(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46366cff260ce9f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46366cff260ce9f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46366CFF260CE9F6,
        GROUP_NAME,
        "count_rust_haml_vue_46366cff260ce9f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46366cff260ce9f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46366cff260ce9f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46366cff260ce9f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46366cff260ce9f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46366cff260ce9f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46366cff260ce9f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46366cff260ce9f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46366cff260ce9f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46366cff260ce9f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46366cff260ce9f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46366cff260ce9f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46366cff260ce9f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46366cff260ce9f6)]
    fn reference_46366cff260ce9f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46366cff260ce9f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca0118590cee2eae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA0118590CEE2EAE,
        GROUP_NAME,
        "count_rust_quick_search_posttype_taxono_ca0118590cee2eae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca0118590cee2eae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca0118590cee2eae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca0118590cee2eae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca0118590cee2eae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca0118590cee2eae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca0118590cee2eae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca0118590cee2eae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca0118590cee2eae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca0118590cee2eae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca0118590cee2eae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca0118590cee2eae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca0118590cee2eae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca0118590cee2eae)]
    fn rust_ca0118590cee2eae(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca0118590cee2eae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca0118590cee2eae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA0118590CEE2EAE,
        GROUP_NAME,
        "count_rust_quick_search_posttype_taxono_ca0118590cee2eae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca0118590cee2eae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca0118590cee2eae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca0118590cee2eae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca0118590cee2eae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca0118590cee2eae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca0118590cee2eae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca0118590cee2eae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca0118590cee2eae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca0118590cee2eae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca0118590cee2eae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca0118590cee2eae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca0118590cee2eae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca0118590cee2eae)]
    fn reference_ca0118590cee2eae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca0118590cee2eae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_61c00da8d71509ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_61C00DA8D71509FF,
        GROUP_NAME,
        "count_pcre_rubygems_custom_core_ext_61c00da8d71509ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_61c00da8d71509ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_61c00da8d71509ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_61c00da8d71509ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_61c00da8d71509ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_61c00da8d71509ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_61c00da8d71509ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_61c00da8d71509ff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_61c00da8d71509ff)]
    #[bench::space_run(args = (8usize), setup = setup_native_61c00da8d71509ff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_61c00da8d71509ff)]
    #[bench::alternating(args = (10usize), setup = setup_native_61c00da8d71509ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_61c00da8d71509ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_61c00da8d71509ff)]
    fn native_61c00da8d71509ff(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_61c00da8d71509ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_61c00da8d71509ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_61C00DA8D71509FF,
        GROUP_NAME,
        "count_rust_rubygems_custom_core_ext_61c00da8d71509ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_61c00da8d71509ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_61c00da8d71509ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_61c00da8d71509ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_61c00da8d71509ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_61c00da8d71509ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_61c00da8d71509ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_61c00da8d71509ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_61c00da8d71509ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_61c00da8d71509ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_61c00da8d71509ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_61c00da8d71509ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_61c00da8d71509ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_61c00da8d71509ff)]
    fn rust_61c00da8d71509ff(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_61c00da8d71509ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_61c00da8d71509ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_61C00DA8D71509FF,
        GROUP_NAME,
        "count_rust_rubygems_custom_core_ext_61c00da8d71509ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_61c00da8d71509ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_61c00da8d71509ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_61c00da8d71509ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_61c00da8d71509ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_61c00da8d71509ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_61c00da8d71509ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_61c00da8d71509ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_61c00da8d71509ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_61c00da8d71509ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_61c00da8d71509ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_61c00da8d71509ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_61c00da8d71509ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_61c00da8d71509ff)]
    fn reference_61c00da8d71509ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_61c00da8d71509ff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a90c5c9dc754a920(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A90C5C9DC754A920,
        GROUP_NAME,
        "count_pcre_evolution_rate_percentage_a90c5c9dc754a920"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a90c5c9dc754a920)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a90c5c9dc754a920)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a90c5c9dc754a920)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a90c5c9dc754a920)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a90c5c9dc754a920)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a90c5c9dc754a920)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a90c5c9dc754a920)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a90c5c9dc754a920)]
    #[bench::space_run(args = (8usize), setup = setup_native_a90c5c9dc754a920)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a90c5c9dc754a920)]
    #[bench::alternating(args = (10usize), setup = setup_native_a90c5c9dc754a920)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a90c5c9dc754a920)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a90c5c9dc754a920)]
    fn native_a90c5c9dc754a920(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a90c5c9dc754a920"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a90c5c9dc754a920(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A90C5C9DC754A920,
        GROUP_NAME,
        "count_rust_evolution_rate_percentage_a90c5c9dc754a920"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a90c5c9dc754a920)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a90c5c9dc754a920)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a90c5c9dc754a920)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a90c5c9dc754a920)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a90c5c9dc754a920)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a90c5c9dc754a920)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a90c5c9dc754a920)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a90c5c9dc754a920)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a90c5c9dc754a920)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a90c5c9dc754a920)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a90c5c9dc754a920)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a90c5c9dc754a920)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a90c5c9dc754a920)]
    fn rust_a90c5c9dc754a920(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a90c5c9dc754a920"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a90c5c9dc754a920(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A90C5C9DC754A920,
        GROUP_NAME,
        "count_rust_evolution_rate_percentage_a90c5c9dc754a920"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a90c5c9dc754a920)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a90c5c9dc754a920)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a90c5c9dc754a920)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a90c5c9dc754a920)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a90c5c9dc754a920)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a90c5c9dc754a920)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a90c5c9dc754a920)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a90c5c9dc754a920)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a90c5c9dc754a920)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a90c5c9dc754a920)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a90c5c9dc754a920)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a90c5c9dc754a920)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a90c5c9dc754a920)]
    fn reference_a90c5c9dc754a920(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a90c5c9dc754a920"
        );
        std::hint::black_box(result)
    }
    fn setup_native_65347e97651d683f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_65347E97651D683F,
        GROUP_NAME,
        "count_pcre_yaml_yml_json_z_65347e97651d683f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_65347e97651d683f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_65347e97651d683f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_65347e97651d683f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_65347e97651d683f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_65347e97651d683f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_65347e97651d683f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_65347e97651d683f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_65347e97651d683f)]
    #[bench::space_run(args = (8usize), setup = setup_native_65347e97651d683f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_65347e97651d683f)]
    #[bench::alternating(args = (10usize), setup = setup_native_65347e97651d683f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_65347e97651d683f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_65347e97651d683f)]
    fn native_65347e97651d683f(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_65347e97651d683f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_65347e97651d683f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_65347E97651D683F,
        GROUP_NAME,
        "count_rust_yaml_yml_json_z_65347e97651d683f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_65347e97651d683f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_65347e97651d683f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_65347e97651d683f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_65347e97651d683f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_65347e97651d683f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_65347e97651d683f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_65347e97651d683f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_65347e97651d683f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_65347e97651d683f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_65347e97651d683f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_65347e97651d683f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_65347e97651d683f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_65347e97651d683f)]
    fn rust_65347e97651d683f(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_65347e97651d683f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_65347e97651d683f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_65347E97651D683F,
        GROUP_NAME,
        "count_rust_yaml_yml_json_z_65347e97651d683f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_65347e97651d683f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_65347e97651d683f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_65347e97651d683f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_65347e97651d683f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_65347e97651d683f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_65347e97651d683f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_65347e97651d683f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_65347e97651d683f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_65347e97651d683f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_65347e97651d683f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_65347e97651d683f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_65347e97651d683f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_65347e97651d683f)]
    fn reference_65347e97651d683f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_65347e97651d683f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6744d03efa1d1734(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6744D03EFA1D1734,
        GROUP_NAME,
        "count_pcre_php_ini_conf_6744d03efa1d1734"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6744d03efa1d1734)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6744d03efa1d1734)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6744d03efa1d1734)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6744d03efa1d1734)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6744d03efa1d1734)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6744d03efa1d1734)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6744d03efa1d1734)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6744d03efa1d1734)]
    #[bench::space_run(args = (8usize), setup = setup_native_6744d03efa1d1734)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6744d03efa1d1734)]
    #[bench::alternating(args = (10usize), setup = setup_native_6744d03efa1d1734)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6744d03efa1d1734)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6744d03efa1d1734)]
    fn native_6744d03efa1d1734(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6744d03efa1d1734"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6744d03efa1d1734(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6744D03EFA1D1734,
        GROUP_NAME,
        "count_rust_php_ini_conf_6744d03efa1d1734"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6744d03efa1d1734)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6744d03efa1d1734)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6744d03efa1d1734)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6744d03efa1d1734)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6744d03efa1d1734)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6744d03efa1d1734)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6744d03efa1d1734)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6744d03efa1d1734)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6744d03efa1d1734)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6744d03efa1d1734)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6744d03efa1d1734)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6744d03efa1d1734)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6744d03efa1d1734)]
    fn rust_6744d03efa1d1734(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6744d03efa1d1734"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6744d03efa1d1734(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6744D03EFA1D1734,
        GROUP_NAME,
        "count_rust_php_ini_conf_6744d03efa1d1734"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6744d03efa1d1734)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6744d03efa1d1734)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6744d03efa1d1734)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6744d03efa1d1734)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6744d03efa1d1734)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6744d03efa1d1734)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6744d03efa1d1734)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6744d03efa1d1734)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6744d03efa1d1734)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6744d03efa1d1734)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6744d03efa1d1734)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6744d03efa1d1734)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6744d03efa1d1734)]
    fn reference_6744d03efa1d1734(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6744d03efa1d1734"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b454d67654d12364(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B454D67654D12364,
        GROUP_NAME,
        "count_pcre_gcm_ccm_poly1305_b454d67654d12364"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b454d67654d12364)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b454d67654d12364)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b454d67654d12364)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b454d67654d12364)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b454d67654d12364)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b454d67654d12364)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b454d67654d12364)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b454d67654d12364)]
    #[bench::space_run(args = (8usize), setup = setup_native_b454d67654d12364)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b454d67654d12364)]
    #[bench::alternating(args = (10usize), setup = setup_native_b454d67654d12364)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b454d67654d12364)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b454d67654d12364)]
    fn native_b454d67654d12364(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b454d67654d12364"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b454d67654d12364(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B454D67654D12364,
        GROUP_NAME,
        "count_rust_gcm_ccm_poly1305_b454d67654d12364"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b454d67654d12364)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b454d67654d12364)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b454d67654d12364)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b454d67654d12364)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b454d67654d12364)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b454d67654d12364)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b454d67654d12364)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b454d67654d12364)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b454d67654d12364)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b454d67654d12364)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b454d67654d12364)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b454d67654d12364)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b454d67654d12364)]
    fn rust_b454d67654d12364(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b454d67654d12364"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b454d67654d12364(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B454D67654D12364,
        GROUP_NAME,
        "count_rust_gcm_ccm_poly1305_b454d67654d12364"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b454d67654d12364)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b454d67654d12364)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b454d67654d12364)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b454d67654d12364)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b454d67654d12364)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b454d67654d12364)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b454d67654d12364)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b454d67654d12364)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b454d67654d12364)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b454d67654d12364)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b454d67654d12364)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b454d67654d12364)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b454d67654d12364)]
    fn reference_b454d67654d12364(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b454d67654d12364"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3d84b5c1f9a54d7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3D84B5C1F9A54D7D,
        GROUP_NAME,
        "count_pcre_designation_alpha_beta_rc_3d84b5c1f9a54d7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3d84b5c1f9a54d7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3d84b5c1f9a54d7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3d84b5c1f9a54d7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3d84b5c1f9a54d7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3d84b5c1f9a54d7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3d84b5c1f9a54d7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3d84b5c1f9a54d7d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3d84b5c1f9a54d7d)]
    #[bench::space_run(args = (8usize), setup = setup_native_3d84b5c1f9a54d7d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3d84b5c1f9a54d7d)]
    #[bench::alternating(args = (10usize), setup = setup_native_3d84b5c1f9a54d7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3d84b5c1f9a54d7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3d84b5c1f9a54d7d)]
    fn native_3d84b5c1f9a54d7d(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3d84b5c1f9a54d7d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3d84b5c1f9a54d7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3D84B5C1F9A54D7D,
        GROUP_NAME,
        "count_rust_designation_alpha_beta_rc_3d84b5c1f9a54d7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3d84b5c1f9a54d7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3d84b5c1f9a54d7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3d84b5c1f9a54d7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3d84b5c1f9a54d7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3d84b5c1f9a54d7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3d84b5c1f9a54d7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3d84b5c1f9a54d7d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3d84b5c1f9a54d7d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3d84b5c1f9a54d7d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3d84b5c1f9a54d7d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3d84b5c1f9a54d7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3d84b5c1f9a54d7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3d84b5c1f9a54d7d)]
    fn rust_3d84b5c1f9a54d7d(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3d84b5c1f9a54d7d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d84b5c1f9a54d7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D84B5C1F9A54D7D,
        GROUP_NAME,
        "count_rust_designation_alpha_beta_rc_3d84b5c1f9a54d7d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d84b5c1f9a54d7d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d84b5c1f9a54d7d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d84b5c1f9a54d7d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d84b5c1f9a54d7d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d84b5c1f9a54d7d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d84b5c1f9a54d7d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d84b5c1f9a54d7d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d84b5c1f9a54d7d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d84b5c1f9a54d7d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d84b5c1f9a54d7d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d84b5c1f9a54d7d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d84b5c1f9a54d7d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d84b5c1f9a54d7d)]
    fn reference_3d84b5c1f9a54d7d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d84b5c1f9a54d7d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_754f1e2ccb1aeec2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_754F1E2CCB1AEEC2,
        GROUP_NAME,
        "count_pcre_jpg_jpeg_gif_png_754f1e2ccb1aeec2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_754f1e2ccb1aeec2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_754f1e2ccb1aeec2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_754f1e2ccb1aeec2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_754f1e2ccb1aeec2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_754f1e2ccb1aeec2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_754f1e2ccb1aeec2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_754f1e2ccb1aeec2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_754f1e2ccb1aeec2)]
    #[bench::space_run(args = (8usize), setup = setup_native_754f1e2ccb1aeec2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_754f1e2ccb1aeec2)]
    #[bench::alternating(args = (10usize), setup = setup_native_754f1e2ccb1aeec2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_754f1e2ccb1aeec2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_754f1e2ccb1aeec2)]
    fn native_754f1e2ccb1aeec2(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_754f1e2ccb1aeec2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_754f1e2ccb1aeec2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_754F1E2CCB1AEEC2,
        GROUP_NAME,
        "count_rust_jpg_jpeg_gif_png_754f1e2ccb1aeec2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_754f1e2ccb1aeec2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_754f1e2ccb1aeec2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_754f1e2ccb1aeec2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_754f1e2ccb1aeec2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_754f1e2ccb1aeec2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_754f1e2ccb1aeec2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_754f1e2ccb1aeec2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_754f1e2ccb1aeec2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_754f1e2ccb1aeec2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_754f1e2ccb1aeec2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_754f1e2ccb1aeec2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_754f1e2ccb1aeec2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_754f1e2ccb1aeec2)]
    fn rust_754f1e2ccb1aeec2(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_754f1e2ccb1aeec2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_754f1e2ccb1aeec2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_754F1E2CCB1AEEC2,
        GROUP_NAME,
        "count_rust_jpg_jpeg_gif_png_754f1e2ccb1aeec2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_754f1e2ccb1aeec2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_754f1e2ccb1aeec2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_754f1e2ccb1aeec2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_754f1e2ccb1aeec2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_754f1e2ccb1aeec2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_754f1e2ccb1aeec2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_754f1e2ccb1aeec2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_754f1e2ccb1aeec2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_754f1e2ccb1aeec2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_754f1e2ccb1aeec2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_754f1e2ccb1aeec2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_754f1e2ccb1aeec2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_754f1e2ccb1aeec2)]
    fn reference_754f1e2ccb1aeec2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_754f1e2ccb1aeec2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dafe3d2723c1d5b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DAFE3D2723C1D5B8,
        GROUP_NAME,
        "count_pcre_jpg_jpe_jpeg_gif_dafe3d2723c1d5b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dafe3d2723c1d5b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dafe3d2723c1d5b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dafe3d2723c1d5b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dafe3d2723c1d5b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dafe3d2723c1d5b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dafe3d2723c1d5b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dafe3d2723c1d5b8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dafe3d2723c1d5b8)]
    #[bench::space_run(args = (8usize), setup = setup_native_dafe3d2723c1d5b8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dafe3d2723c1d5b8)]
    #[bench::alternating(args = (10usize), setup = setup_native_dafe3d2723c1d5b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dafe3d2723c1d5b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dafe3d2723c1d5b8)]
    fn native_dafe3d2723c1d5b8(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dafe3d2723c1d5b8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dafe3d2723c1d5b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DAFE3D2723C1D5B8,
        GROUP_NAME,
        "count_rust_jpg_jpe_jpeg_gif_dafe3d2723c1d5b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dafe3d2723c1d5b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dafe3d2723c1d5b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dafe3d2723c1d5b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dafe3d2723c1d5b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dafe3d2723c1d5b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dafe3d2723c1d5b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dafe3d2723c1d5b8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dafe3d2723c1d5b8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dafe3d2723c1d5b8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dafe3d2723c1d5b8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dafe3d2723c1d5b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dafe3d2723c1d5b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dafe3d2723c1d5b8)]
    fn rust_dafe3d2723c1d5b8(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dafe3d2723c1d5b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dafe3d2723c1d5b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DAFE3D2723C1D5B8,
        GROUP_NAME,
        "count_rust_jpg_jpe_jpeg_gif_dafe3d2723c1d5b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dafe3d2723c1d5b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dafe3d2723c1d5b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dafe3d2723c1d5b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dafe3d2723c1d5b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dafe3d2723c1d5b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dafe3d2723c1d5b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dafe3d2723c1d5b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dafe3d2723c1d5b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dafe3d2723c1d5b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dafe3d2723c1d5b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dafe3d2723c1d5b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dafe3d2723c1d5b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dafe3d2723c1d5b8)]
    fn reference_dafe3d2723c1d5b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dafe3d2723c1d5b8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e81c5f58cf36c1b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E81C5F58CF36C1B1,
        GROUP_NAME,
        "count_pcre_js_css_less_ico_e81c5f58cf36c1b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e81c5f58cf36c1b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e81c5f58cf36c1b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e81c5f58cf36c1b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e81c5f58cf36c1b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e81c5f58cf36c1b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e81c5f58cf36c1b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e81c5f58cf36c1b1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e81c5f58cf36c1b1)]
    #[bench::space_run(args = (8usize), setup = setup_native_e81c5f58cf36c1b1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e81c5f58cf36c1b1)]
    #[bench::alternating(args = (10usize), setup = setup_native_e81c5f58cf36c1b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e81c5f58cf36c1b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e81c5f58cf36c1b1)]
    fn native_e81c5f58cf36c1b1(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e81c5f58cf36c1b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e81c5f58cf36c1b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E81C5F58CF36C1B1,
        GROUP_NAME,
        "count_rust_js_css_less_ico_e81c5f58cf36c1b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e81c5f58cf36c1b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e81c5f58cf36c1b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e81c5f58cf36c1b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e81c5f58cf36c1b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e81c5f58cf36c1b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e81c5f58cf36c1b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e81c5f58cf36c1b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e81c5f58cf36c1b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e81c5f58cf36c1b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e81c5f58cf36c1b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e81c5f58cf36c1b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e81c5f58cf36c1b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e81c5f58cf36c1b1)]
    fn rust_e81c5f58cf36c1b1(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e81c5f58cf36c1b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e81c5f58cf36c1b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E81C5F58CF36C1B1,
        GROUP_NAME,
        "count_rust_js_css_less_ico_e81c5f58cf36c1b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e81c5f58cf36c1b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e81c5f58cf36c1b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e81c5f58cf36c1b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e81c5f58cf36c1b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e81c5f58cf36c1b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e81c5f58cf36c1b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e81c5f58cf36c1b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e81c5f58cf36c1b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e81c5f58cf36c1b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e81c5f58cf36c1b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e81c5f58cf36c1b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e81c5f58cf36c1b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e81c5f58cf36c1b1)]
    fn reference_e81c5f58cf36c1b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e81c5f58cf36c1b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26da861b8bae6eaa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_26DA861B8BAE6EAA,
        GROUP_NAME,
        "count_rust_a_std_in_out_26da861b8bae6eaa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_26da861b8bae6eaa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26da861b8bae6eaa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26da861b8bae6eaa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26da861b8bae6eaa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26da861b8bae6eaa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26da861b8bae6eaa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26da861b8bae6eaa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26da861b8bae6eaa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26da861b8bae6eaa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26da861b8bae6eaa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26da861b8bae6eaa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26da861b8bae6eaa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26da861b8bae6eaa)]
    fn rust_26da861b8bae6eaa(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26da861b8bae6eaa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26da861b8bae6eaa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26DA861B8BAE6EAA,
        GROUP_NAME,
        "count_rust_a_std_in_out_26da861b8bae6eaa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26da861b8bae6eaa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26da861b8bae6eaa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26da861b8bae6eaa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26da861b8bae6eaa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26da861b8bae6eaa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26da861b8bae6eaa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26da861b8bae6eaa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26da861b8bae6eaa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26da861b8bae6eaa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26da861b8bae6eaa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26da861b8bae6eaa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26da861b8bae6eaa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26da861b8bae6eaa)]
    fn reference_26da861b8bae6eaa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26da861b8bae6eaa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b3801aa8a0b480a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B3801AA8A0B480A3,
        GROUP_NAME,
        "count_rust_a_print_f_say_b3801aa8a0b480a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b3801aa8a0b480a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b3801aa8a0b480a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b3801aa8a0b480a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b3801aa8a0b480a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b3801aa8a0b480a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b3801aa8a0b480a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b3801aa8a0b480a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b3801aa8a0b480a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b3801aa8a0b480a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b3801aa8a0b480a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b3801aa8a0b480a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b3801aa8a0b480a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b3801aa8a0b480a3)]
    fn rust_b3801aa8a0b480a3(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b3801aa8a0b480a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b3801aa8a0b480a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B3801AA8A0B480A3,
        GROUP_NAME,
        "count_rust_a_print_f_say_b3801aa8a0b480a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b3801aa8a0b480a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b3801aa8a0b480a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b3801aa8a0b480a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b3801aa8a0b480a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b3801aa8a0b480a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b3801aa8a0b480a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b3801aa8a0b480a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b3801aa8a0b480a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b3801aa8a0b480a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b3801aa8a0b480a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b3801aa8a0b480a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b3801aa8a0b480a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b3801aa8a0b480a3)]
    fn reference_b3801aa8a0b480a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b3801aa8a0b480a3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_559aef8d275d2378(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_559AEF8D275D2378,
        GROUP_NAME,
        "count_pcre_sinatra_base_main_show_559aef8d275d2378"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_559aef8d275d2378)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_559aef8d275d2378)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_559aef8d275d2378)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_559aef8d275d2378)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_559aef8d275d2378)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_559aef8d275d2378)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_559aef8d275d2378)]
    #[bench::zero_run(args = (7usize), setup = setup_native_559aef8d275d2378)]
    #[bench::space_run(args = (8usize), setup = setup_native_559aef8d275d2378)]
    #[bench::newline_run(args = (9usize), setup = setup_native_559aef8d275d2378)]
    #[bench::alternating(args = (10usize), setup = setup_native_559aef8d275d2378)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_559aef8d275d2378)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_559aef8d275d2378)]
    fn native_559aef8d275d2378(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_559aef8d275d2378"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_559aef8d275d2378(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_559AEF8D275D2378,
        GROUP_NAME,
        "count_rust_sinatra_base_main_show_559aef8d275d2378"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_559aef8d275d2378)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_559aef8d275d2378)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_559aef8d275d2378)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_559aef8d275d2378)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_559aef8d275d2378)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_559aef8d275d2378)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_559aef8d275d2378)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_559aef8d275d2378)]
    #[bench::space_run(args = (8usize), setup = setup_rust_559aef8d275d2378)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_559aef8d275d2378)]
    #[bench::alternating(args = (10usize), setup = setup_rust_559aef8d275d2378)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_559aef8d275d2378)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_559aef8d275d2378)]
    fn rust_559aef8d275d2378(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_559aef8d275d2378"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_559aef8d275d2378(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_559AEF8D275D2378,
        GROUP_NAME,
        "count_rust_sinatra_base_main_show_559aef8d275d2378"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_559aef8d275d2378)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_559aef8d275d2378)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_559aef8d275d2378)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_559aef8d275d2378)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_559aef8d275d2378)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_559aef8d275d2378)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_559aef8d275d2378)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_559aef8d275d2378)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_559aef8d275d2378)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_559aef8d275d2378)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_559aef8d275d2378)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_559aef8d275d2378)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_559aef8d275d2378)]
    fn reference_559aef8d275d2378(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_559aef8d275d2378"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4cf1bd79e153cca2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4CF1BD79E153CCA2,
        GROUP_NAME,
        "count_pcre_sql_tar_gz_t_4cf1bd79e153cca2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4cf1bd79e153cca2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4cf1bd79e153cca2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4cf1bd79e153cca2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4cf1bd79e153cca2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4cf1bd79e153cca2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4cf1bd79e153cca2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4cf1bd79e153cca2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4cf1bd79e153cca2)]
    #[bench::space_run(args = (8usize), setup = setup_native_4cf1bd79e153cca2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4cf1bd79e153cca2)]
    #[bench::alternating(args = (10usize), setup = setup_native_4cf1bd79e153cca2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4cf1bd79e153cca2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4cf1bd79e153cca2)]
    fn native_4cf1bd79e153cca2(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4cf1bd79e153cca2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4cf1bd79e153cca2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4CF1BD79E153CCA2,
        GROUP_NAME,
        "count_rust_sql_tar_gz_t_4cf1bd79e153cca2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4cf1bd79e153cca2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4cf1bd79e153cca2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4cf1bd79e153cca2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4cf1bd79e153cca2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4cf1bd79e153cca2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4cf1bd79e153cca2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4cf1bd79e153cca2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4cf1bd79e153cca2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4cf1bd79e153cca2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4cf1bd79e153cca2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4cf1bd79e153cca2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4cf1bd79e153cca2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4cf1bd79e153cca2)]
    fn rust_4cf1bd79e153cca2(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4cf1bd79e153cca2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4cf1bd79e153cca2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4CF1BD79E153CCA2,
        GROUP_NAME,
        "count_rust_sql_tar_gz_t_4cf1bd79e153cca2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4cf1bd79e153cca2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4cf1bd79e153cca2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4cf1bd79e153cca2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4cf1bd79e153cca2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4cf1bd79e153cca2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4cf1bd79e153cca2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4cf1bd79e153cca2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4cf1bd79e153cca2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4cf1bd79e153cca2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4cf1bd79e153cca2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4cf1bd79e153cca2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4cf1bd79e153cca2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4cf1bd79e153cca2)]
    fn reference_4cf1bd79e153cca2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4cf1bd79e153cca2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_17c2c13532bba30d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_17C2C13532BBA30D,
        GROUP_NAME,
        "count_pcre_kfot_kindle_fire_build_17c2c13532bba30d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_17c2c13532bba30d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_17c2c13532bba30d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_17c2c13532bba30d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_17c2c13532bba30d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_17c2c13532bba30d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_17c2c13532bba30d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_17c2c13532bba30d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_17c2c13532bba30d)]
    #[bench::space_run(args = (8usize), setup = setup_native_17c2c13532bba30d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_17c2c13532bba30d)]
    #[bench::alternating(args = (10usize), setup = setup_native_17c2c13532bba30d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_17c2c13532bba30d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_17c2c13532bba30d)]
    fn native_17c2c13532bba30d(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_17c2c13532bba30d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17c2c13532bba30d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_17C2C13532BBA30D,
        GROUP_NAME,
        "count_rust_kfot_kindle_fire_build_17c2c13532bba30d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_17c2c13532bba30d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17c2c13532bba30d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17c2c13532bba30d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17c2c13532bba30d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17c2c13532bba30d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17c2c13532bba30d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17c2c13532bba30d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17c2c13532bba30d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17c2c13532bba30d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17c2c13532bba30d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17c2c13532bba30d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17c2c13532bba30d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17c2c13532bba30d)]
    fn rust_17c2c13532bba30d(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17c2c13532bba30d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17c2c13532bba30d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17C2C13532BBA30D,
        GROUP_NAME,
        "count_rust_kfot_kindle_fire_build_17c2c13532bba30d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17c2c13532bba30d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17c2c13532bba30d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17c2c13532bba30d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17c2c13532bba30d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17c2c13532bba30d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17c2c13532bba30d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17c2c13532bba30d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17c2c13532bba30d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17c2c13532bba30d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17c2c13532bba30d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17c2c13532bba30d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17c2c13532bba30d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17c2c13532bba30d)]
    fn reference_17c2c13532bba30d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17c2c13532bba30d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8af9797ca30db87e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8AF9797CA30DB87E,
        GROUP_NAME,
        "count_pcre_kfote_amazon_kindle_fire2_8af9797ca30db87e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8af9797ca30db87e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8af9797ca30db87e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8af9797ca30db87e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8af9797ca30db87e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8af9797ca30db87e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8af9797ca30db87e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8af9797ca30db87e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8af9797ca30db87e)]
    #[bench::space_run(args = (8usize), setup = setup_native_8af9797ca30db87e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8af9797ca30db87e)]
    #[bench::alternating(args = (10usize), setup = setup_native_8af9797ca30db87e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8af9797ca30db87e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8af9797ca30db87e)]
    fn native_8af9797ca30db87e(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8af9797ca30db87e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8af9797ca30db87e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8AF9797CA30DB87E,
        GROUP_NAME,
        "count_rust_kfote_amazon_kindle_fire2_8af9797ca30db87e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8af9797ca30db87e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8af9797ca30db87e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8af9797ca30db87e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8af9797ca30db87e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8af9797ca30db87e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8af9797ca30db87e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8af9797ca30db87e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8af9797ca30db87e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8af9797ca30db87e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8af9797ca30db87e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8af9797ca30db87e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8af9797ca30db87e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8af9797ca30db87e)]
    fn rust_8af9797ca30db87e(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8af9797ca30db87e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8af9797ca30db87e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8AF9797CA30DB87E,
        GROUP_NAME,
        "count_rust_kfote_amazon_kindle_fire2_8af9797ca30db87e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8af9797ca30db87e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8af9797ca30db87e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8af9797ca30db87e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8af9797ca30db87e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8af9797ca30db87e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8af9797ca30db87e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8af9797ca30db87e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8af9797ca30db87e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8af9797ca30db87e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8af9797ca30db87e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8af9797ca30db87e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8af9797ca30db87e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8af9797ca30db87e)]
    fn reference_8af9797ca30db87e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8af9797ca30db87e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c85fa80b3029bbe7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C85FA80B3029BBE7,
        GROUP_NAME,
        "count_rust_a_b_b_lib_c85fa80b3029bbe7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c85fa80b3029bbe7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c85fa80b3029bbe7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c85fa80b3029bbe7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c85fa80b3029bbe7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c85fa80b3029bbe7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c85fa80b3029bbe7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c85fa80b3029bbe7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c85fa80b3029bbe7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c85fa80b3029bbe7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c85fa80b3029bbe7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c85fa80b3029bbe7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c85fa80b3029bbe7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c85fa80b3029bbe7)]
    fn rust_c85fa80b3029bbe7(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c85fa80b3029bbe7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c85fa80b3029bbe7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C85FA80B3029BBE7,
        GROUP_NAME,
        "count_rust_a_b_b_lib_c85fa80b3029bbe7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c85fa80b3029bbe7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c85fa80b3029bbe7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c85fa80b3029bbe7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c85fa80b3029bbe7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c85fa80b3029bbe7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c85fa80b3029bbe7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c85fa80b3029bbe7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c85fa80b3029bbe7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c85fa80b3029bbe7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c85fa80b3029bbe7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c85fa80b3029bbe7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c85fa80b3029bbe7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c85fa80b3029bbe7)]
    fn reference_c85fa80b3029bbe7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c85fa80b3029bbe7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0245270409aec0b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_0245270409AEC0B3, GROUP_NAME, "count_pcre_rss_0245270409aec0b3")]
    #[bench::empty(args = (0usize), setup = setup_native_0245270409aec0b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0245270409aec0b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0245270409aec0b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0245270409aec0b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0245270409aec0b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0245270409aec0b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0245270409aec0b3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0245270409aec0b3)]
    #[bench::space_run(args = (8usize), setup = setup_native_0245270409aec0b3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0245270409aec0b3)]
    #[bench::alternating(args = (10usize), setup = setup_native_0245270409aec0b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0245270409aec0b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0245270409aec0b3)]
    fn native_0245270409aec0b3(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0245270409aec0b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0245270409aec0b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0245270409AEC0B3, GROUP_NAME, "count_rust_rss_0245270409aec0b3")]
    #[bench::empty(args = (0usize), setup = setup_rust_0245270409aec0b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0245270409aec0b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0245270409aec0b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0245270409aec0b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0245270409aec0b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0245270409aec0b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0245270409aec0b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0245270409aec0b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0245270409aec0b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0245270409aec0b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0245270409aec0b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0245270409aec0b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0245270409aec0b3)]
    fn rust_0245270409aec0b3(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0245270409aec0b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0245270409aec0b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0245270409AEC0B3,
        GROUP_NAME,
        "count_rust_rss_0245270409aec0b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0245270409aec0b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0245270409aec0b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0245270409aec0b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0245270409aec0b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0245270409aec0b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0245270409aec0b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0245270409aec0b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0245270409aec0b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0245270409aec0b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0245270409aec0b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0245270409aec0b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0245270409aec0b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0245270409aec0b3)]
    fn reference_0245270409aec0b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0245270409aec0b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a5564038000e35ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A5564038000E35FF,
        GROUP_NAME,
        "count_rust_a_utf8_b_a5564038000e35ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a5564038000e35ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a5564038000e35ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a5564038000e35ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a5564038000e35ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a5564038000e35ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a5564038000e35ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a5564038000e35ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a5564038000e35ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a5564038000e35ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a5564038000e35ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a5564038000e35ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a5564038000e35ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a5564038000e35ff)]
    fn rust_a5564038000e35ff(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a5564038000e35ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a5564038000e35ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A5564038000E35FF,
        GROUP_NAME,
        "count_rust_a_utf8_b_a5564038000e35ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a5564038000e35ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a5564038000e35ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a5564038000e35ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a5564038000e35ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a5564038000e35ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a5564038000e35ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a5564038000e35ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a5564038000e35ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a5564038000e35ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a5564038000e35ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a5564038000e35ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a5564038000e35ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a5564038000e35ff)]
    fn reference_a5564038000e35ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a5564038000e35ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9ce11e6f85bee441(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9CE11E6F85BEE441,
        GROUP_NAME,
        "count_rust_pl_p_lm_psgi_9ce11e6f85bee441"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9ce11e6f85bee441)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9ce11e6f85bee441)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9ce11e6f85bee441)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9ce11e6f85bee441)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9ce11e6f85bee441)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9ce11e6f85bee441)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9ce11e6f85bee441)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9ce11e6f85bee441)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9ce11e6f85bee441)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9ce11e6f85bee441)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9ce11e6f85bee441)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9ce11e6f85bee441)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9ce11e6f85bee441)]
    fn rust_9ce11e6f85bee441(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9ce11e6f85bee441"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9ce11e6f85bee441(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9CE11E6F85BEE441,
        GROUP_NAME,
        "count_rust_pl_p_lm_psgi_9ce11e6f85bee441"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9ce11e6f85bee441)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9ce11e6f85bee441)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9ce11e6f85bee441)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9ce11e6f85bee441)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9ce11e6f85bee441)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9ce11e6f85bee441)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9ce11e6f85bee441)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9ce11e6f85bee441)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9ce11e6f85bee441)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9ce11e6f85bee441)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9ce11e6f85bee441)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9ce11e6f85bee441)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9ce11e6f85bee441)]
    fn reference_9ce11e6f85bee441(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9ce11e6f85bee441"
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
                criterion::BenchmarkId::new(NATIVE_58A6B8C13C802849.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_58a6b8c13c802849(regime);
                    bencher.iter(|| native_58a6b8c13c802849(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_58A6B8C13C802849.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_58a6b8c13c802849(regime);
                    bencher.iter(|| rust_58a6b8c13c802849(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_58A6B8C13C802849.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_58a6b8c13c802849(regime);
                    bencher.iter(|| reference_58a6b8c13c802849(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D2CED92FE5124E85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d2ced92fe5124e85(regime);
                    bencher.iter(|| rust_d2ced92fe5124e85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D2CED92FE5124E85.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d2ced92fe5124e85(regime);
                    bencher.iter(|| reference_d2ced92fe5124e85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2FE70BAAEAFA7B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2fe70baaeafa7b9(regime);
                    bencher.iter(|| rust_c2fe70baaeafa7b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2FE70BAAEAFA7B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2fe70baaeafa7b9(regime);
                    bencher.iter(|| reference_c2fe70baaeafa7b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D898324765CC4C49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d898324765cc4c49(regime);
                    bencher.iter(|| rust_d898324765cc4c49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D898324765CC4C49.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d898324765cc4c49(regime);
                    bencher.iter(|| reference_d898324765cc4c49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4B145CA1C4B5CD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4b145ca1c4b5cd6(regime);
                    bencher.iter(|| rust_e4b145ca1c4b5cd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4B145CA1C4B5CD6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4b145ca1c4b5cd6(regime);
                    bencher.iter(|| reference_e4b145ca1c4b5cd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD760F9CF540DFE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd760f9cf540dfe3(regime);
                    bencher.iter(|| rust_bd760f9cf540dfe3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD760F9CF540DFE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd760f9cf540dfe3(regime);
                    bencher.iter(|| reference_bd760f9cf540dfe3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_379A7F5D1B47F014.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_379a7f5d1b47f014(regime);
                    bencher.iter(|| native_379a7f5d1b47f014(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_379A7F5D1B47F014.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_379a7f5d1b47f014(regime);
                    bencher.iter(|| rust_379a7f5d1b47f014(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_379A7F5D1B47F014.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_379a7f5d1b47f014(regime);
                    bencher.iter(|| reference_379a7f5d1b47f014(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DA7013E212444503.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_da7013e212444503(regime);
                    bencher.iter(|| native_da7013e212444503(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA7013E212444503.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da7013e212444503(regime);
                    bencher.iter(|| rust_da7013e212444503(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA7013E212444503.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da7013e212444503(regime);
                    bencher.iter(|| reference_da7013e212444503(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CD279CB5A06EFC29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cd279cb5a06efc29(regime);
                    bencher.iter(|| native_cd279cb5a06efc29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD279CB5A06EFC29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd279cb5a06efc29(regime);
                    bencher.iter(|| rust_cd279cb5a06efc29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD279CB5A06EFC29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd279cb5a06efc29(regime);
                    bencher.iter(|| reference_cd279cb5a06efc29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B41D77767533F7FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b41d77767533f7ff(regime);
                    bencher.iter(|| native_b41d77767533f7ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B41D77767533F7FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b41d77767533f7ff(regime);
                    bencher.iter(|| rust_b41d77767533f7ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B41D77767533F7FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b41d77767533f7ff(regime);
                    bencher.iter(|| reference_b41d77767533f7ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_111A65624390F8F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_111a65624390f8f9(regime);
                    bencher.iter(|| native_111a65624390f8f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_111A65624390F8F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_111a65624390f8f9(regime);
                    bencher.iter(|| rust_111a65624390f8f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_111A65624390F8F9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_111a65624390f8f9(regime);
                    bencher.iter(|| reference_111a65624390f8f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_46366CFF260CE9F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_46366cff260ce9f6(regime);
                    bencher.iter(|| native_46366cff260ce9f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_46366CFF260CE9F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46366cff260ce9f6(regime);
                    bencher.iter(|| rust_46366cff260ce9f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46366CFF260CE9F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46366cff260ce9f6(regime);
                    bencher.iter(|| reference_46366cff260ce9f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA0118590CEE2EAE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca0118590cee2eae(regime);
                    bencher.iter(|| rust_ca0118590cee2eae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA0118590CEE2EAE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca0118590cee2eae(regime);
                    bencher.iter(|| reference_ca0118590cee2eae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_61C00DA8D71509FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_61c00da8d71509ff(regime);
                    bencher.iter(|| native_61c00da8d71509ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_61C00DA8D71509FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_61c00da8d71509ff(regime);
                    bencher.iter(|| rust_61c00da8d71509ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_61C00DA8D71509FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_61c00da8d71509ff(regime);
                    bencher.iter(|| reference_61c00da8d71509ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A90C5C9DC754A920.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a90c5c9dc754a920(regime);
                    bencher.iter(|| native_a90c5c9dc754a920(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A90C5C9DC754A920.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a90c5c9dc754a920(regime);
                    bencher.iter(|| rust_a90c5c9dc754a920(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A90C5C9DC754A920.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a90c5c9dc754a920(regime);
                    bencher.iter(|| reference_a90c5c9dc754a920(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_65347E97651D683F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_65347e97651d683f(regime);
                    bencher.iter(|| native_65347e97651d683f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_65347E97651D683F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_65347e97651d683f(regime);
                    bencher.iter(|| rust_65347e97651d683f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_65347E97651D683F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_65347e97651d683f(regime);
                    bencher.iter(|| reference_65347e97651d683f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6744D03EFA1D1734.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6744d03efa1d1734(regime);
                    bencher.iter(|| native_6744d03efa1d1734(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6744D03EFA1D1734.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6744d03efa1d1734(regime);
                    bencher.iter(|| rust_6744d03efa1d1734(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6744D03EFA1D1734.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6744d03efa1d1734(regime);
                    bencher.iter(|| reference_6744d03efa1d1734(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B454D67654D12364.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b454d67654d12364(regime);
                    bencher.iter(|| native_b454d67654d12364(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B454D67654D12364.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b454d67654d12364(regime);
                    bencher.iter(|| rust_b454d67654d12364(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B454D67654D12364.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b454d67654d12364(regime);
                    bencher.iter(|| reference_b454d67654d12364(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3D84B5C1F9A54D7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3d84b5c1f9a54d7d(regime);
                    bencher.iter(|| native_3d84b5c1f9a54d7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3D84B5C1F9A54D7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3d84b5c1f9a54d7d(regime);
                    bencher.iter(|| rust_3d84b5c1f9a54d7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D84B5C1F9A54D7D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d84b5c1f9a54d7d(regime);
                    bencher.iter(|| reference_3d84b5c1f9a54d7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_754F1E2CCB1AEEC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_754f1e2ccb1aeec2(regime);
                    bencher.iter(|| native_754f1e2ccb1aeec2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_754F1E2CCB1AEEC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_754f1e2ccb1aeec2(regime);
                    bencher.iter(|| rust_754f1e2ccb1aeec2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_754F1E2CCB1AEEC2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_754f1e2ccb1aeec2(regime);
                    bencher.iter(|| reference_754f1e2ccb1aeec2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DAFE3D2723C1D5B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dafe3d2723c1d5b8(regime);
                    bencher.iter(|| native_dafe3d2723c1d5b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DAFE3D2723C1D5B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dafe3d2723c1d5b8(regime);
                    bencher.iter(|| rust_dafe3d2723c1d5b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DAFE3D2723C1D5B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dafe3d2723c1d5b8(regime);
                    bencher.iter(|| reference_dafe3d2723c1d5b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E81C5F58CF36C1B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e81c5f58cf36c1b1(regime);
                    bencher.iter(|| native_e81c5f58cf36c1b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E81C5F58CF36C1B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e81c5f58cf36c1b1(regime);
                    bencher.iter(|| rust_e81c5f58cf36c1b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E81C5F58CF36C1B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e81c5f58cf36c1b1(regime);
                    bencher.iter(|| reference_e81c5f58cf36c1b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26DA861B8BAE6EAA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26da861b8bae6eaa(regime);
                    bencher.iter(|| rust_26da861b8bae6eaa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26DA861B8BAE6EAA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26da861b8bae6eaa(regime);
                    bencher.iter(|| reference_26da861b8bae6eaa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B3801AA8A0B480A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b3801aa8a0b480a3(regime);
                    bencher.iter(|| rust_b3801aa8a0b480a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B3801AA8A0B480A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b3801aa8a0b480a3(regime);
                    bencher.iter(|| reference_b3801aa8a0b480a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_559AEF8D275D2378.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_559aef8d275d2378(regime);
                    bencher.iter(|| native_559aef8d275d2378(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_559AEF8D275D2378.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_559aef8d275d2378(regime);
                    bencher.iter(|| rust_559aef8d275d2378(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_559AEF8D275D2378.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_559aef8d275d2378(regime);
                    bencher.iter(|| reference_559aef8d275d2378(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4CF1BD79E153CCA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4cf1bd79e153cca2(regime);
                    bencher.iter(|| native_4cf1bd79e153cca2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4CF1BD79E153CCA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4cf1bd79e153cca2(regime);
                    bencher.iter(|| rust_4cf1bd79e153cca2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4CF1BD79E153CCA2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4cf1bd79e153cca2(regime);
                    bencher.iter(|| reference_4cf1bd79e153cca2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_17C2C13532BBA30D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_17c2c13532bba30d(regime);
                    bencher.iter(|| native_17c2c13532bba30d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17C2C13532BBA30D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17c2c13532bba30d(regime);
                    bencher.iter(|| rust_17c2c13532bba30d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17C2C13532BBA30D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17c2c13532bba30d(regime);
                    bencher.iter(|| reference_17c2c13532bba30d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8AF9797CA30DB87E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8af9797ca30db87e(regime);
                    bencher.iter(|| native_8af9797ca30db87e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8AF9797CA30DB87E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8af9797ca30db87e(regime);
                    bencher.iter(|| rust_8af9797ca30db87e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8AF9797CA30DB87E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8af9797ca30db87e(regime);
                    bencher.iter(|| reference_8af9797ca30db87e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C85FA80B3029BBE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c85fa80b3029bbe7(regime);
                    bencher.iter(|| rust_c85fa80b3029bbe7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C85FA80B3029BBE7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c85fa80b3029bbe7(regime);
                    bencher.iter(|| reference_c85fa80b3029bbe7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0245270409AEC0B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0245270409aec0b3(regime);
                    bencher.iter(|| native_0245270409aec0b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0245270409AEC0B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0245270409aec0b3(regime);
                    bencher.iter(|| rust_0245270409aec0b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0245270409AEC0B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0245270409aec0b3(regime);
                    bencher.iter(|| reference_0245270409aec0b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A5564038000E35FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a5564038000e35ff(regime);
                    bencher.iter(|| rust_a5564038000e35ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A5564038000E35FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a5564038000e35ff(regime);
                    bencher.iter(|| reference_a5564038000e35ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9CE11E6F85BEE441.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9ce11e6f85bee441(regime);
                    bencher.iter(|| rust_9ce11e6f85bee441(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9CE11E6F85BEE441.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9ce11e6f85bee441(regime);
                    bencher.iter(|| reference_9ce11e6f85bee441(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_58A6B8C13C802849 , RUST_58A6B8C13C802849 , REFERENCE_58A6B8C13C802849 , RUST_D2CED92FE5124E85 , REFERENCE_D2CED92FE5124E85 , RUST_C2FE70BAAEAFA7B9 , REFERENCE_C2FE70BAAEAFA7B9 , RUST_D898324765CC4C49 , REFERENCE_D898324765CC4C49 , RUST_E4B145CA1C4B5CD6 , REFERENCE_E4B145CA1C4B5CD6 , RUST_BD760F9CF540DFE3 , REFERENCE_BD760F9CF540DFE3 , NATIVE_379A7F5D1B47F014 , RUST_379A7F5D1B47F014 , REFERENCE_379A7F5D1B47F014 , NATIVE_DA7013E212444503 , RUST_DA7013E212444503 , REFERENCE_DA7013E212444503 , NATIVE_CD279CB5A06EFC29 , RUST_CD279CB5A06EFC29 , REFERENCE_CD279CB5A06EFC29 , NATIVE_B41D77767533F7FF , RUST_B41D77767533F7FF , REFERENCE_B41D77767533F7FF , NATIVE_111A65624390F8F9 , RUST_111A65624390F8F9 , REFERENCE_111A65624390F8F9 , NATIVE_46366CFF260CE9F6 , RUST_46366CFF260CE9F6 , REFERENCE_46366CFF260CE9F6 , RUST_CA0118590CEE2EAE , REFERENCE_CA0118590CEE2EAE , NATIVE_61C00DA8D71509FF , RUST_61C00DA8D71509FF , REFERENCE_61C00DA8D71509FF , NATIVE_A90C5C9DC754A920 , RUST_A90C5C9DC754A920 , REFERENCE_A90C5C9DC754A920 , NATIVE_65347E97651D683F , RUST_65347E97651D683F , REFERENCE_65347E97651D683F , NATIVE_6744D03EFA1D1734 , RUST_6744D03EFA1D1734 , REFERENCE_6744D03EFA1D1734 , NATIVE_B454D67654D12364 , RUST_B454D67654D12364 , REFERENCE_B454D67654D12364 , NATIVE_3D84B5C1F9A54D7D , RUST_3D84B5C1F9A54D7D , REFERENCE_3D84B5C1F9A54D7D , NATIVE_754F1E2CCB1AEEC2 , RUST_754F1E2CCB1AEEC2 , REFERENCE_754F1E2CCB1AEEC2 , NATIVE_DAFE3D2723C1D5B8 , RUST_DAFE3D2723C1D5B8 , REFERENCE_DAFE3D2723C1D5B8 , NATIVE_E81C5F58CF36C1B1 , RUST_E81C5F58CF36C1B1 , REFERENCE_E81C5F58CF36C1B1 , RUST_26DA861B8BAE6EAA , REFERENCE_26DA861B8BAE6EAA , RUST_B3801AA8A0B480A3 , REFERENCE_B3801AA8A0B480A3 , NATIVE_559AEF8D275D2378 , RUST_559AEF8D275D2378 , REFERENCE_559AEF8D275D2378 , NATIVE_4CF1BD79E153CCA2 , RUST_4CF1BD79E153CCA2 , REFERENCE_4CF1BD79E153CCA2 , NATIVE_17C2C13532BBA30D , RUST_17C2C13532BBA30D , REFERENCE_17C2C13532BBA30D , NATIVE_8AF9797CA30DB87E , RUST_8AF9797CA30DB87E , REFERENCE_8AF9797CA30DB87E , RUST_C85FA80B3029BBE7 , REFERENCE_C85FA80B3029BBE7 , NATIVE_0245270409AEC0B3 , RUST_0245270409AEC0B3 , REFERENCE_0245270409AEC0B3 , RUST_A5564038000E35FF , REFERENCE_A5564038000E35FF , RUST_9CE11E6F85BEE441 , REFERENCE_9CE11E6F85BEE441] , } , } ,);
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
