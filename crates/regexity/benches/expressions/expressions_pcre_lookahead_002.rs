//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_lookahead_002";
regexity::regex!(
    Native0,
    "(\\+\\+|\\*\\*|->|\\.\\?|\\.\\*|&(?=[a-zA-Z_]|@\\\")|\\?|\\|\\||\\.{2,3})",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "(\\\\*)(?=\"|\\z)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "(\\d)(\\d\\d\\d)(?!\\d)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "(\\d{3})(?=\\d)", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "(\\n\\s+\\S+__ANON__[^\\n]+)?\\n\\s+eval[^\\n]+\\n\\s+Error::subs::try[^\\n]+(?=\\n)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "(\\n\\s+\\S+__ANON__[^\\n]+)?\\n\\s+eval[^\\n]+\\n\\s+Error::subs::run_clauses[^\\n]+\\n\\s+Error::subs::try[^\\n]+(?=\\n)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "(^[ \\t]+)?((#)(?:\\s*((@)internal)(?=\\s|$))?)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "(^[ \\t]+)?(?=#)", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "(^[ \\t]+)?(?=//)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "(^|/)(?!\\.\\./)([^/]+)/\\.\\./", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "(^|[-_ \\s])([A-Z]+)(?=[-_ \\s]|$)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "(const)(?=\\s*\\()", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "(qr)\\s*(?!=>)([^\\s\\w'\\{\\[\\(\\<])",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "-?(?:\\d{1,12}\\.\\d{1,3}|\\d{1,15})(?![\\d.])",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    ".*?(\\$(?![0-9])(?:[a-zA-Z0-9-_]|(?:\\[!\"#$%&'\\(\\)*+,.\\/:;<=>?@\\[\\]^{|}~]))+)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "/(?!-|api/)([^/]+(?:/[^/]+)+?)(?:\\.git)?(?=/-/|/uploads/|/wikis/|/?\\z)",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "<%(?:(?:(?!<%).)*?\\brender\\b((?:(?!%>).)*?))%>",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "<[^>]*?((?=<)|>|$)", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "=?\\s*(:(.?[=<>^])?[0-9dxXbconeEfFgG=,+-\\.^%#\\s]*)?(}|(?=\")|(?=\n))",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "@[\\d.]+(?=-full$|$)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "@codeCoverageIgnore(?![A-Za-z])", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "@import\\s*(?:url\\(\\s*)?['\"]?(?![a-z]+:)(?!\\/\\/)([^'\"\\()]+)['\"]?\\s*\\)?\\s*;",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "[\"><']|&(?!([a-zA-Z]+|(#\\d+)|(#[xX][\\dA-Fa-f]+));)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Native23, "[\\\\\"]|#(?=[@{$])", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "[A-Za-z]+(?=\\W)", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, "[a-z0-9_.-]+@[a-z0-9_.-]+(?!.*<)", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "[a-zA-Z_]\\w*(?:,\\s*[a-zA-Z_]\\w*)*(?=\\s*(?:=|:=))",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "\\#\\s+locals:\\s+\\((.*?)\\)(?=\\s*-?%>|\\s*$)",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Native28, "\\$(?![a-zA-Z][a-zA-Z0-9_-]*)", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Native29, "\\$(?=[^\\s\\w'\\{\\[\\<])", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "\\$(?=[^\\s\\w\\\\'\\{\\[\\<])", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "\\((?![^'\"]*['\"][^'\"]*$)", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2607usize,
        id: "515cd5c6939bcdc8",
        pattern: "(\\+\\+|\\*\\*|->|\\.\\?|\\.\\*|&(?=[a-zA-Z_]|@\\\")|\\?|\\|\\||\\.{2,3})",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/ziglang/sublime-zig-language/blob/c16d871ccccb3749f5a4b824f3fd44b143114565/Syntaxes/Zig.tmLanguage.json",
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
            "regex parse error:\n    (\\+\\+|\\*\\*|->|\\.\\?|\\.\\*|&(?=[a-zA-Z_]|@\\\")|\\?|\\|\\||\\.{2,3})\n                             ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 2696usize,
        id: "f202c2036d4da20d",
        pattern: "(\\\\*)(?=\"|\\z)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/Win32/ShellQuote.pm",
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
            "regex parse error:\n    (\\\\*)(?=\"|\\z)\n         ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 2712usize,
        id: "33d68c5b2cbc92b6",
        pattern: "(\\d)(\\d\\d\\d)(?!\\d)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/IUPAC.pm",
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
            "regex parse error:\n    (\\d)(\\d\\d\\d)(?!\\d)\n                ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 2789usize,
        id: "9d562a7d8f647e34",
        pattern: "(\\d{3})(?=\\d)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/dev-cmd/formula-analytics.rb",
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
            "regex parse error:\n    (\\d{3})(?=\\d)\n           ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 2799usize,
        id: "b1c6fb1609ca5133",
        pattern: "(\\n\\s+\\S+__ANON__[^\\n]+)?\\n\\s+eval[^\\n]+\\n\\s+Error::subs::try[^\\n]+(?=\\n)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/FromCPAN/Error.pm",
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
            "regex parse error:\n    (\\n\\s+\\S+__ANON__[^\\n]+)?\\n\\s+eval[^\\n]+\\n\\s+Error::subs::try[^\\n]+(?=\\n)\n                                                                       ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 2798usize,
        id: "bc503f6752cb9c29",
        pattern: "(\\n\\s+\\S+__ANON__[^\\n]+)?\\n\\s+eval[^\\n]+\\n\\s+Error::subs::run_clauses[^\\n]+\\n\\s+Error::subs::try[^\\n]+(?=\\n)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/FromCPAN/Error.pm",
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
            "regex parse error:\n    (\\n\\s+\\S+__ANON__[^\\n]+)?\\n\\s+eval[^\\n]+\\n\\s+Error::subs::run_clauses[^\\n]+\\n\\s+Error::subs::try[^\\n]+(?=\\n)\n                                                                                                          ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 2893usize,
        id: "98d93692e6878c6a",
        pattern: "(^[ \\t]+)?((#)(?:\\s*((@)internal)(?=\\s|$))?)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/AnimalLogic/AL_usd_vscode_extension/blob/69b7e01df6446487c2d0c6124ba48aa7b38be686/syntaxes/usd.tmLanguage.json",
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
            "regex parse error:\n    (^[ \\t]+)?((#)(?:\\s*((@)internal)(?=\\s|$))?)\n                                     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 2894usize,
        id: "3acb475448281440",
        pattern: "(^[ \\t]+)?(?=#)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/Digital-EDA/Digital-IDE/blob/a2ac69c5c589929ca92d5b50a6f3c44535a394bb/syntaxes/vvp.tmLanguage.json",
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
            "regex parse error:\n    (^[ \\t]+)?(?=#)\n              ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 2895usize,
        id: "78431536d7ada25d",
        pattern: "(^[ \\t]+)?(?=//)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/ibraasif/capl-vector/blob/8e1a90b483521dc339faf9e1fb94ae91221a595d/syntaxes/capl.tmLanguage.json",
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
            "regex parse error:\n    (^[ \\t]+)?(?=//)\n              ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 2936usize,
        id: "8110108de8a46efa",
        pattern: "(^|/)(?!\\.\\./)([^/]+)/\\.\\./",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Core/Asset/CssOptimizer.php",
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
            "regex parse error:\n    (^|/)(?!\\.\\./)([^/]+)/\\.\\./\n         ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 2943usize,
        id: "5ea12b9dbfbe0f25",
        pattern: "(^|[-_ \\s])([A-Z]+)(?=[-_ \\s]|$)",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Support/Str.php",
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
            "regex parse error:\n    (^|[-_ \\s])([A-Z]+)(?=[-_ \\s]|$)\n                       ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 3028usize,
        id: "5197e2d495702f77",
        pattern: "(const)(?=\\s*\\()",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/vlang/vscode-vlang/blob/cd91c608ea6852ec2f258a3552d27d65f665f470/syntaxes/v.tmLanguage.json",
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
            "regex parse error:\n    (const)(?=\\s*\\()\n           ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 3175usize,
        id: "0cf804d0a3eb864e",
        pattern: "(qr)\\s*(?!=>)([^\\s\\w'\\{\\[\\(\\<])",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/bscan/PerlNavigator/blob/60360a31913316f58e196e8986dcc1447415d6cf/server/perl.tmLanguage.json",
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
            "regex parse error:\n    (qr)\\s*(?!=>)([^\\s\\w'\\{\\[\\(\\<])\n           ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 3350usize,
        id: "dac90651e4fbf07d",
        pattern: "-?(?:\\d{1,12}\\.\\d{1,3}|\\d{1,15})(?![\\d.])",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/WebLink/LinkTemplateHeaderParser.php",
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
            "regex parse error:\n    -?(?:\\d{1,12}\\.\\d{1,3}|\\d{1,15})(?![\\d.])\n                                    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 3449usize,
        id: "8a14566ae3afe837",
        pattern: ".*?(\\$(?![0-9])(?:[a-zA-Z0-9-_]|(?:\\[!\"#$%&'\\(\\)*+,.\\/:;<=>?@\\[\\]^{|}~]))+)",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Storefront/Theme/Validator/SCSSValidator.php",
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
            "regex parse error:\n    .*?(\\$(?![0-9])(?:[a-zA-Z0-9-_]|(?:\\[!\"#$%&'\\(\\)*+,.\\/:;<=>?@\\[\\]^{|}~]))+)\n          ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 3566usize,
        id: "43cda01430e80a33",
        pattern: "/(?!-|api/)([^/]+(?:/[^/]+)+?)(?:\\.git)?(?=/-/|/uploads/|/wikis/|/?\\z)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/vulns/identify.rb",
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
            "regex parse error:\n    /(?!-|api/)([^/]+(?:/[^/]+)+?)(?:\\.git)?(?=/-/|/uploads/|/wikis/|/?\\z)\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 4227usize,
        id: "4664a18aff6cda58",
        pattern: "<%(?:(?:(?!<%).)*?\\brender\\b((?:(?!%>).)*?))%>",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionview/lib/action_view/dependency_tracker/erb_tracker.rb",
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
            "regex parse error:\n    <%(?:(?:(?!<%).)*?\\brender\\b((?:(?!%>).)*?))%>\n            ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 4308usize,
        id: "3419fad59cfcfdf0",
        pattern: "<[^>]*?((?=<)|>|$)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
            "regex parse error:\n    <[^>]*?((?=<)|>|$)\n            ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 4495usize,
        id: "ae2f9b3cc801f1cc",
        pattern: "=?\\s*(:(.?[=<>^])?[0-9dxXbconeEfFgG=,+-\\.^%#\\s]*)?(}|(?=\")|(?=\n))",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/sashi0034/angel-lsp/blob/7bc77b071dc6e4dd3872a20f84c7211d73b47b3e/angelscript.tmLanguage.json",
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
            "regex parse error:\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n1: =?\\s*(:(.?[=<>^])?[0-9dxXbconeEfFgG=,+-\\.^%#\\s]*)?(}|(?=\")|(?=\n                                                        ^^^\n2: ))\n~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 4548usize,
        id: "8f9f5e15221f081f",
        pattern: "@[\\d.]+(?=-full$|$)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/tap.rb",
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
            "regex parse error:\n    @[\\d.]+(?=-full$|$)\n           ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 4564usize,
        id: "f19ecf6afae570f5",
        pattern: "@codeCoverageIgnore(?![A-Za-z])",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/DevOps/StaticAnalyze/PHPStan/Rules/CodeCoverageIgnoreEvaluationRule.php",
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
            "regex parse error:\n    @codeCoverageIgnore(?![A-Za-z])\n                       ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 4567usize,
        id: "4aa4326967aa06a8",
        pattern: "@import\\s*(?:url\\(\\s*)?['\"]?(?![a-z]+:)(?!\\/\\/)([^'\"\\()]+)['\"]?\\s*\\)?\\s*;",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Core/Asset/CssOptimizer.php",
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
            "regex parse error:\n    @import\\s*(?:url\\(\\s*)?['\"]?(?![a-z]+:)(?!\\/\\/)([^'\"\\()]+)['\"]?\\s*\\)?\\s*;\n                                ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 5337usize,
        id: "c004773e4e66076e",
        pattern: "[\"><']|&(?!([a-zA-Z]+|(#\\d+)|(#[xX][\\dA-Fa-f]+));)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activesupport/lib/active_support/core_ext/erb/util.rb",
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
            "regex parse error:\n    [\"><']|&(?!([a-zA-Z]+|(#\\d+)|(#[xX][\\dA-Fa-f]+));)\n            ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 5647usize,
        id: "97098887d72152dc",
        pattern: "[\\\\\"]|#(?=[@{$])",
        engine: "Ruby Onigmo",
        url: "https://github.com/rubocop/rubocop/blob/503d95b7ae5b714a01c58e542194ec6f3be03213/lib/rubocop/cop/lint/literal_in_interpolation.rb",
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
            "regex parse error:\n    [\\\\\"]|#(?=[@{$])\n           ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 5589usize,
        id: "1b1c6d6fb961636a",
        pattern: "[A-Za-z]+(?=\\W)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/MinecraftCommands/syntax-mcfunction/blob/cb179b5cad5d5add8557f32bc77f2a714f409879/mcfunction.tmLanguage.json",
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
            "regex parse error:\n    [A-Za-z]+(?=\\W)\n             ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 6143usize,
        id: "0f4058497f90acd8",
        pattern: "[a-z0-9_.-]+@[a-z0-9_.-]+(?!.*<)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-mail.php",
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
            "regex parse error:\n    [a-z0-9_.-]+@[a-z0-9_.-]+(?!.*<)\n                             ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 6191usize,
        id: "96d5366d1372e3cc",
        pattern: "[a-zA-Z_]\\w*(?:,\\s*[a-zA-Z_]\\w*)*(?=\\s*(?:=|:=))",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/vlang/vscode-vlang/blob/cd91c608ea6852ec2f258a3552d27d65f665f470/syntaxes/v.tmLanguage.json",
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
            "regex parse error:\n    [a-zA-Z_]\\w*(?:,\\s*[a-zA-Z_]\\w*)*(?=\\s*(?:=|:=))\n                                     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 6240usize,
        id: "d9e7a3f152e53bf9",
        pattern: "\\#\\s+locals:\\s+\\((.*?)\\)(?=\\s*-?%>|\\s*$)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionview/lib/action_view/template.rb",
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
            "regex parse error:\n    \\#\\s+locals:\\s+\\((.*?)\\)(?=\\s*-?%>|\\s*$)\n                            ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 6245usize,
        id: "cd1d7cddc1e0f024",
        pattern: "\\$(?![a-zA-Z][a-zA-Z0-9_-]*)",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Storefront/Theme/ThemeConfigValueAccessor.php",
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
            "regex parse error:\n    \\$(?![a-zA-Z][a-zA-Z0-9_-]*)\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 6248usize,
        id: "10ab1fce17eca755",
        pattern: "\\$(?=[^\\s\\w'\\{\\[\\<])",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/bscan/PerlNavigator/blob/60360a31913316f58e196e8986dcc1447415d6cf/server/perl.tmLanguage.json",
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
            "regex parse error:\n    \\$(?=[^\\s\\w'\\{\\[\\<])\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 6249usize,
        id: "d10593748a1337e5",
        pattern: "\\$(?=[^\\s\\w\\\\'\\{\\[\\<])",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/bscan/PerlNavigator/blob/60360a31913316f58e196e8986dcc1447415d6cf/server/perl.tmLanguage.json",
        dialect: "pcre",
        native: Some(native_count_30),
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
            "regex parse error:\n    \\$(?=[^\\s\\w\\\\'\\{\\[\\<])\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 6373usize,
        id: "9ec3fbcd6f125ca7",
        pattern: "\\((?![^'\"]*['\"][^'\"]*$)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/connection_adapters/sqlite3_adapter.rb",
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
            "regex parse error:\n    \\((?![^'\"]*['\"][^'\"]*$)\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_515cd5c6939bcdc8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_515CD5C6939BCDC8,
        GROUP_NAME,
        "count_pcre_a_za_z_2_515cd5c6939bcdc8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_515cd5c6939bcdc8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_515cd5c6939bcdc8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_515cd5c6939bcdc8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_515cd5c6939bcdc8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_515cd5c6939bcdc8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_515cd5c6939bcdc8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_515cd5c6939bcdc8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_515cd5c6939bcdc8)]
    #[bench::space_run(args = (8usize), setup = setup_native_515cd5c6939bcdc8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_515cd5c6939bcdc8)]
    #[bench::alternating(args = (10usize), setup = setup_native_515cd5c6939bcdc8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_515cd5c6939bcdc8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_515cd5c6939bcdc8)]
    fn native_515cd5c6939bcdc8(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_515cd5c6939bcdc8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f202c2036d4da20d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F202C2036D4DA20D, GROUP_NAME, "count_pcre_z_f202c2036d4da20d")]
    #[bench::empty(args = (0usize), setup = setup_native_f202c2036d4da20d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f202c2036d4da20d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f202c2036d4da20d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f202c2036d4da20d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f202c2036d4da20d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f202c2036d4da20d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f202c2036d4da20d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f202c2036d4da20d)]
    #[bench::space_run(args = (8usize), setup = setup_native_f202c2036d4da20d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f202c2036d4da20d)]
    #[bench::alternating(args = (10usize), setup = setup_native_f202c2036d4da20d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f202c2036d4da20d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f202c2036d4da20d)]
    fn native_f202c2036d4da20d(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f202c2036d4da20d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_33d68c5b2cbc92b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_33D68C5B2CBC92B6,
        GROUP_NAME,
        "count_pcre_d_d_d_d_33d68c5b2cbc92b6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_33d68c5b2cbc92b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_33d68c5b2cbc92b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_33d68c5b2cbc92b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_33d68c5b2cbc92b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_33d68c5b2cbc92b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_33d68c5b2cbc92b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_33d68c5b2cbc92b6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_33d68c5b2cbc92b6)]
    #[bench::space_run(args = (8usize), setup = setup_native_33d68c5b2cbc92b6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_33d68c5b2cbc92b6)]
    #[bench::alternating(args = (10usize), setup = setup_native_33d68c5b2cbc92b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_33d68c5b2cbc92b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_33d68c5b2cbc92b6)]
    fn native_33d68c5b2cbc92b6(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_33d68c5b2cbc92b6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9d562a7d8f647e34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9D562A7D8F647E34,
        GROUP_NAME,
        "count_pcre_d_3_d_9d562a7d8f647e34"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9d562a7d8f647e34)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9d562a7d8f647e34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9d562a7d8f647e34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9d562a7d8f647e34)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9d562a7d8f647e34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9d562a7d8f647e34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9d562a7d8f647e34)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9d562a7d8f647e34)]
    #[bench::space_run(args = (8usize), setup = setup_native_9d562a7d8f647e34)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9d562a7d8f647e34)]
    #[bench::alternating(args = (10usize), setup = setup_native_9d562a7d8f647e34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9d562a7d8f647e34)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9d562a7d8f647e34)]
    fn native_9d562a7d8f647e34(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9d562a7d8f647e34"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1c6fb1609ca5133(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B1C6FB1609CA5133,
        GROUP_NAME,
        "count_pcre_n_s_s_anon_b1c6fb1609ca5133"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b1c6fb1609ca5133)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1c6fb1609ca5133)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1c6fb1609ca5133)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1c6fb1609ca5133)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1c6fb1609ca5133)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1c6fb1609ca5133)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1c6fb1609ca5133)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1c6fb1609ca5133)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1c6fb1609ca5133)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1c6fb1609ca5133)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1c6fb1609ca5133)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1c6fb1609ca5133)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1c6fb1609ca5133)]
    fn native_b1c6fb1609ca5133(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1c6fb1609ca5133"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bc503f6752cb9c29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BC503F6752CB9C29,
        GROUP_NAME,
        "count_pcre_n_s_s_anon_bc503f6752cb9c29"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bc503f6752cb9c29)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bc503f6752cb9c29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bc503f6752cb9c29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bc503f6752cb9c29)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bc503f6752cb9c29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bc503f6752cb9c29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bc503f6752cb9c29)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bc503f6752cb9c29)]
    #[bench::space_run(args = (8usize), setup = setup_native_bc503f6752cb9c29)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bc503f6752cb9c29)]
    #[bench::alternating(args = (10usize), setup = setup_native_bc503f6752cb9c29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bc503f6752cb9c29)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bc503f6752cb9c29)]
    fn native_bc503f6752cb9c29(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bc503f6752cb9c29"
        );
        std::hint::black_box(result)
    }
    fn setup_native_98d93692e6878c6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_98D93692E6878C6A,
        GROUP_NAME,
        "count_pcre_t_s_internal_s_98d93692e6878c6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_98d93692e6878c6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_98d93692e6878c6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_98d93692e6878c6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_98d93692e6878c6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_98d93692e6878c6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_98d93692e6878c6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_98d93692e6878c6a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_98d93692e6878c6a)]
    #[bench::space_run(args = (8usize), setup = setup_native_98d93692e6878c6a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_98d93692e6878c6a)]
    #[bench::alternating(args = (10usize), setup = setup_native_98d93692e6878c6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_98d93692e6878c6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_98d93692e6878c6a)]
    fn native_98d93692e6878c6a(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_98d93692e6878c6a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3acb475448281440(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_3ACB475448281440, GROUP_NAME, "count_pcre_t_3acb475448281440")]
    #[bench::empty(args = (0usize), setup = setup_native_3acb475448281440)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3acb475448281440)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3acb475448281440)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3acb475448281440)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3acb475448281440)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3acb475448281440)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3acb475448281440)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3acb475448281440)]
    #[bench::space_run(args = (8usize), setup = setup_native_3acb475448281440)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3acb475448281440)]
    #[bench::alternating(args = (10usize), setup = setup_native_3acb475448281440)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3acb475448281440)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3acb475448281440)]
    fn native_3acb475448281440(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3acb475448281440"
        );
        std::hint::black_box(result)
    }
    fn setup_native_78431536d7ada25d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_78431536D7ADA25D, GROUP_NAME, "count_pcre_t_78431536d7ada25d")]
    #[bench::empty(args = (0usize), setup = setup_native_78431536d7ada25d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_78431536d7ada25d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_78431536d7ada25d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_78431536d7ada25d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_78431536d7ada25d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_78431536d7ada25d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_78431536d7ada25d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_78431536d7ada25d)]
    #[bench::space_run(args = (8usize), setup = setup_native_78431536d7ada25d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_78431536d7ada25d)]
    #[bench::alternating(args = (10usize), setup = setup_native_78431536d7ada25d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_78431536d7ada25d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_78431536d7ada25d)]
    fn native_78431536d7ada25d(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_78431536d7ada25d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8110108de8a46efa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8110108DE8A46EFA,
        GROUP_NAME,
        "count_pcre_pattern_8110108de8a46efa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8110108de8a46efa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8110108de8a46efa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8110108de8a46efa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8110108de8a46efa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8110108de8a46efa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8110108de8a46efa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8110108de8a46efa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8110108de8a46efa)]
    #[bench::space_run(args = (8usize), setup = setup_native_8110108de8a46efa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8110108de8a46efa)]
    #[bench::alternating(args = (10usize), setup = setup_native_8110108de8a46efa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8110108de8a46efa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8110108de8a46efa)]
    fn native_8110108de8a46efa(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8110108de8a46efa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5ea12b9dbfbe0f25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5EA12B9DBFBE0F25,
        GROUP_NAME,
        "count_pcre_s_a_z_s_5ea12b9dbfbe0f25"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ea12b9dbfbe0f25)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ea12b9dbfbe0f25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ea12b9dbfbe0f25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ea12b9dbfbe0f25)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ea12b9dbfbe0f25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ea12b9dbfbe0f25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ea12b9dbfbe0f25)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ea12b9dbfbe0f25)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ea12b9dbfbe0f25)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ea12b9dbfbe0f25)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ea12b9dbfbe0f25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ea12b9dbfbe0f25)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ea12b9dbfbe0f25)]
    fn native_5ea12b9dbfbe0f25(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ea12b9dbfbe0f25"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5197e2d495702f77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5197E2D495702F77,
        GROUP_NAME,
        "count_pcre_const_s_5197e2d495702f77"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5197e2d495702f77)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5197e2d495702f77)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5197e2d495702f77)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5197e2d495702f77)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5197e2d495702f77)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5197e2d495702f77)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5197e2d495702f77)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5197e2d495702f77)]
    #[bench::space_run(args = (8usize), setup = setup_native_5197e2d495702f77)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5197e2d495702f77)]
    #[bench::alternating(args = (10usize), setup = setup_native_5197e2d495702f77)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5197e2d495702f77)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5197e2d495702f77)]
    fn native_5197e2d495702f77(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5197e2d495702f77"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0cf804d0a3eb864e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0CF804D0A3EB864E,
        GROUP_NAME,
        "count_pcre_qr_s_s_w_0cf804d0a3eb864e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0cf804d0a3eb864e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0cf804d0a3eb864e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0cf804d0a3eb864e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0cf804d0a3eb864e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0cf804d0a3eb864e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0cf804d0a3eb864e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0cf804d0a3eb864e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0cf804d0a3eb864e)]
    #[bench::space_run(args = (8usize), setup = setup_native_0cf804d0a3eb864e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0cf804d0a3eb864e)]
    #[bench::alternating(args = (10usize), setup = setup_native_0cf804d0a3eb864e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0cf804d0a3eb864e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0cf804d0a3eb864e)]
    fn native_0cf804d0a3eb864e(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0cf804d0a3eb864e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dac90651e4fbf07d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DAC90651E4FBF07D,
        GROUP_NAME,
        "count_pcre_d_1_12_d_dac90651e4fbf07d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dac90651e4fbf07d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dac90651e4fbf07d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dac90651e4fbf07d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dac90651e4fbf07d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dac90651e4fbf07d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dac90651e4fbf07d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dac90651e4fbf07d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dac90651e4fbf07d)]
    #[bench::space_run(args = (8usize), setup = setup_native_dac90651e4fbf07d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dac90651e4fbf07d)]
    #[bench::alternating(args = (10usize), setup = setup_native_dac90651e4fbf07d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dac90651e4fbf07d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dac90651e4fbf07d)]
    fn native_dac90651e4fbf07d(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dac90651e4fbf07d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8a14566ae3afe837(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8A14566AE3AFE837,
        GROUP_NAME,
        "count_pcre_0_9_a_za_8a14566ae3afe837"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8a14566ae3afe837)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8a14566ae3afe837)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8a14566ae3afe837)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8a14566ae3afe837)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8a14566ae3afe837)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8a14566ae3afe837)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8a14566ae3afe837)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8a14566ae3afe837)]
    #[bench::space_run(args = (8usize), setup = setup_native_8a14566ae3afe837)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8a14566ae3afe837)]
    #[bench::alternating(args = (10usize), setup = setup_native_8a14566ae3afe837)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8a14566ae3afe837)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8a14566ae3afe837)]
    fn native_8a14566ae3afe837(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8a14566ae3afe837"
        );
        std::hint::black_box(result)
    }
    fn setup_native_43cda01430e80a33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_43CDA01430E80A33,
        GROUP_NAME,
        "count_pcre_api_git_uploads_wikis_43cda01430e80a33"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_43cda01430e80a33)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_43cda01430e80a33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_43cda01430e80a33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_43cda01430e80a33)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_43cda01430e80a33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_43cda01430e80a33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_43cda01430e80a33)]
    #[bench::zero_run(args = (7usize), setup = setup_native_43cda01430e80a33)]
    #[bench::space_run(args = (8usize), setup = setup_native_43cda01430e80a33)]
    #[bench::newline_run(args = (9usize), setup = setup_native_43cda01430e80a33)]
    #[bench::alternating(args = (10usize), setup = setup_native_43cda01430e80a33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_43cda01430e80a33)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_43cda01430e80a33)]
    fn native_43cda01430e80a33(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_43cda01430e80a33"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4664a18aff6cda58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4664A18AFF6CDA58,
        GROUP_NAME,
        "count_pcre_brender_b_4664a18aff6cda58"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4664a18aff6cda58)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4664a18aff6cda58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4664a18aff6cda58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4664a18aff6cda58)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4664a18aff6cda58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4664a18aff6cda58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4664a18aff6cda58)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4664a18aff6cda58)]
    #[bench::space_run(args = (8usize), setup = setup_native_4664a18aff6cda58)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4664a18aff6cda58)]
    #[bench::alternating(args = (10usize), setup = setup_native_4664a18aff6cda58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4664a18aff6cda58)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4664a18aff6cda58)]
    fn native_4664a18aff6cda58(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4664a18aff6cda58"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3419fad59cfcfdf0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3419FAD59CFCFDF0,
        GROUP_NAME,
        "count_pcre_pattern_3419fad59cfcfdf0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3419fad59cfcfdf0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3419fad59cfcfdf0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3419fad59cfcfdf0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3419fad59cfcfdf0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3419fad59cfcfdf0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3419fad59cfcfdf0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3419fad59cfcfdf0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3419fad59cfcfdf0)]
    #[bench::space_run(args = (8usize), setup = setup_native_3419fad59cfcfdf0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3419fad59cfcfdf0)]
    #[bench::alternating(args = (10usize), setup = setup_native_3419fad59cfcfdf0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3419fad59cfcfdf0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3419fad59cfcfdf0)]
    fn native_3419fad59cfcfdf0(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3419fad59cfcfdf0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ae2f9b3cc801f1cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AE2F9B3CC801F1CC,
        GROUP_NAME,
        "count_pcre_s_0_9dxxbconeeffgg_s_ae2f9b3cc801f1cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ae2f9b3cc801f1cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ae2f9b3cc801f1cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ae2f9b3cc801f1cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ae2f9b3cc801f1cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ae2f9b3cc801f1cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ae2f9b3cc801f1cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ae2f9b3cc801f1cc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ae2f9b3cc801f1cc)]
    #[bench::space_run(args = (8usize), setup = setup_native_ae2f9b3cc801f1cc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ae2f9b3cc801f1cc)]
    #[bench::alternating(args = (10usize), setup = setup_native_ae2f9b3cc801f1cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ae2f9b3cc801f1cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ae2f9b3cc801f1cc)]
    fn native_ae2f9b3cc801f1cc(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ae2f9b3cc801f1cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8f9f5e15221f081f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8F9F5E15221F081F,
        GROUP_NAME,
        "count_pcre_d_full_8f9f5e15221f081f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8f9f5e15221f081f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8f9f5e15221f081f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8f9f5e15221f081f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8f9f5e15221f081f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8f9f5e15221f081f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8f9f5e15221f081f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8f9f5e15221f081f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8f9f5e15221f081f)]
    #[bench::space_run(args = (8usize), setup = setup_native_8f9f5e15221f081f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8f9f5e15221f081f)]
    #[bench::alternating(args = (10usize), setup = setup_native_8f9f5e15221f081f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8f9f5e15221f081f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8f9f5e15221f081f)]
    fn native_8f9f5e15221f081f(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8f9f5e15221f081f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f19ecf6afae570f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F19ECF6AFAE570F5,
        GROUP_NAME,
        "count_pcre_codecoverageignore_a_za_z_f19ecf6afae570f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f19ecf6afae570f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f19ecf6afae570f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f19ecf6afae570f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f19ecf6afae570f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f19ecf6afae570f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f19ecf6afae570f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f19ecf6afae570f5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f19ecf6afae570f5)]
    #[bench::space_run(args = (8usize), setup = setup_native_f19ecf6afae570f5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f19ecf6afae570f5)]
    #[bench::alternating(args = (10usize), setup = setup_native_f19ecf6afae570f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f19ecf6afae570f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f19ecf6afae570f5)]
    fn native_f19ecf6afae570f5(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f19ecf6afae570f5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4aa4326967aa06a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4AA4326967AA06A8,
        GROUP_NAME,
        "count_pcre_import_s_url_s_4aa4326967aa06a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4aa4326967aa06a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4aa4326967aa06a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4aa4326967aa06a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4aa4326967aa06a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4aa4326967aa06a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4aa4326967aa06a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4aa4326967aa06a8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4aa4326967aa06a8)]
    #[bench::space_run(args = (8usize), setup = setup_native_4aa4326967aa06a8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4aa4326967aa06a8)]
    #[bench::alternating(args = (10usize), setup = setup_native_4aa4326967aa06a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4aa4326967aa06a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4aa4326967aa06a8)]
    fn native_4aa4326967aa06a8(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4aa4326967aa06a8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c004773e4e66076e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C004773E4E66076E,
        GROUP_NAME,
        "count_pcre_a_za_z_d_c004773e4e66076e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c004773e4e66076e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c004773e4e66076e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c004773e4e66076e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c004773e4e66076e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c004773e4e66076e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c004773e4e66076e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c004773e4e66076e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c004773e4e66076e)]
    #[bench::space_run(args = (8usize), setup = setup_native_c004773e4e66076e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c004773e4e66076e)]
    #[bench::alternating(args = (10usize), setup = setup_native_c004773e4e66076e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c004773e4e66076e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c004773e4e66076e)]
    fn native_c004773e4e66076e(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c004773e4e66076e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_97098887d72152dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_97098887D72152DC,
        GROUP_NAME,
        "count_pcre_pattern_97098887d72152dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_97098887d72152dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_97098887d72152dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_97098887d72152dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_97098887d72152dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_97098887d72152dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_97098887d72152dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_97098887d72152dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_97098887d72152dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_97098887d72152dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_97098887d72152dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_97098887d72152dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_97098887d72152dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_97098887d72152dc)]
    fn native_97098887d72152dc(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_97098887d72152dc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1b1c6d6fb961636a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1B1C6D6FB961636A,
        GROUP_NAME,
        "count_pcre_a_za_z_w_1b1c6d6fb961636a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1b1c6d6fb961636a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1b1c6d6fb961636a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1b1c6d6fb961636a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1b1c6d6fb961636a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1b1c6d6fb961636a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1b1c6d6fb961636a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1b1c6d6fb961636a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1b1c6d6fb961636a)]
    #[bench::space_run(args = (8usize), setup = setup_native_1b1c6d6fb961636a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1b1c6d6fb961636a)]
    #[bench::alternating(args = (10usize), setup = setup_native_1b1c6d6fb961636a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1b1c6d6fb961636a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1b1c6d6fb961636a)]
    fn native_1b1c6d6fb961636a(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1b1c6d6fb961636a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0f4058497f90acd8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0F4058497F90ACD8,
        GROUP_NAME,
        "count_pcre_a_z0_9_a_0f4058497f90acd8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0f4058497f90acd8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0f4058497f90acd8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0f4058497f90acd8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0f4058497f90acd8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0f4058497f90acd8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0f4058497f90acd8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0f4058497f90acd8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0f4058497f90acd8)]
    #[bench::space_run(args = (8usize), setup = setup_native_0f4058497f90acd8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0f4058497f90acd8)]
    #[bench::alternating(args = (10usize), setup = setup_native_0f4058497f90acd8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0f4058497f90acd8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0f4058497f90acd8)]
    fn native_0f4058497f90acd8(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0f4058497f90acd8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_96d5366d1372e3cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_96D5366D1372E3CC,
        GROUP_NAME,
        "count_pcre_a_za_z_w_96d5366d1372e3cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_96d5366d1372e3cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_96d5366d1372e3cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_96d5366d1372e3cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_96d5366d1372e3cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_96d5366d1372e3cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_96d5366d1372e3cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_96d5366d1372e3cc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_96d5366d1372e3cc)]
    #[bench::space_run(args = (8usize), setup = setup_native_96d5366d1372e3cc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_96d5366d1372e3cc)]
    #[bench::alternating(args = (10usize), setup = setup_native_96d5366d1372e3cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_96d5366d1372e3cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_96d5366d1372e3cc)]
    fn native_96d5366d1372e3cc(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_96d5366d1372e3cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d9e7a3f152e53bf9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D9E7A3F152E53BF9,
        GROUP_NAME,
        "count_pcre_s_locals_s_s_d9e7a3f152e53bf9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d9e7a3f152e53bf9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d9e7a3f152e53bf9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d9e7a3f152e53bf9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d9e7a3f152e53bf9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d9e7a3f152e53bf9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d9e7a3f152e53bf9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d9e7a3f152e53bf9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d9e7a3f152e53bf9)]
    #[bench::space_run(args = (8usize), setup = setup_native_d9e7a3f152e53bf9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d9e7a3f152e53bf9)]
    #[bench::alternating(args = (10usize), setup = setup_native_d9e7a3f152e53bf9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d9e7a3f152e53bf9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d9e7a3f152e53bf9)]
    fn native_d9e7a3f152e53bf9(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d9e7a3f152e53bf9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cd1d7cddc1e0f024(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CD1D7CDDC1E0F024,
        GROUP_NAME,
        "count_pcre_a_za_z_a_cd1d7cddc1e0f024"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cd1d7cddc1e0f024)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cd1d7cddc1e0f024)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cd1d7cddc1e0f024)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cd1d7cddc1e0f024)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cd1d7cddc1e0f024)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cd1d7cddc1e0f024)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cd1d7cddc1e0f024)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cd1d7cddc1e0f024)]
    #[bench::space_run(args = (8usize), setup = setup_native_cd1d7cddc1e0f024)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cd1d7cddc1e0f024)]
    #[bench::alternating(args = (10usize), setup = setup_native_cd1d7cddc1e0f024)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cd1d7cddc1e0f024)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cd1d7cddc1e0f024)]
    fn native_cd1d7cddc1e0f024(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cd1d7cddc1e0f024"
        );
        std::hint::black_box(result)
    }
    fn setup_native_10ab1fce17eca755(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_10AB1FCE17ECA755, GROUP_NAME, "count_pcre_s_w_10ab1fce17eca755")]
    #[bench::empty(args = (0usize), setup = setup_native_10ab1fce17eca755)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_10ab1fce17eca755)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_10ab1fce17eca755)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_10ab1fce17eca755)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_10ab1fce17eca755)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_10ab1fce17eca755)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_10ab1fce17eca755)]
    #[bench::zero_run(args = (7usize), setup = setup_native_10ab1fce17eca755)]
    #[bench::space_run(args = (8usize), setup = setup_native_10ab1fce17eca755)]
    #[bench::newline_run(args = (9usize), setup = setup_native_10ab1fce17eca755)]
    #[bench::alternating(args = (10usize), setup = setup_native_10ab1fce17eca755)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_10ab1fce17eca755)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_10ab1fce17eca755)]
    fn native_10ab1fce17eca755(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_10ab1fce17eca755"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d10593748a1337e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_D10593748A1337E5, GROUP_NAME, "count_pcre_s_w_d10593748a1337e5")]
    #[bench::empty(args = (0usize), setup = setup_native_d10593748a1337e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d10593748a1337e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d10593748a1337e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d10593748a1337e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d10593748a1337e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d10593748a1337e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d10593748a1337e5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d10593748a1337e5)]
    #[bench::space_run(args = (8usize), setup = setup_native_d10593748a1337e5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d10593748a1337e5)]
    #[bench::alternating(args = (10usize), setup = setup_native_d10593748a1337e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d10593748a1337e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d10593748a1337e5)]
    fn native_d10593748a1337e5(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d10593748a1337e5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9ec3fbcd6f125ca7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9EC3FBCD6F125CA7,
        GROUP_NAME,
        "count_pcre_pattern_9ec3fbcd6f125ca7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9ec3fbcd6f125ca7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9ec3fbcd6f125ca7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9ec3fbcd6f125ca7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9ec3fbcd6f125ca7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9ec3fbcd6f125ca7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9ec3fbcd6f125ca7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9ec3fbcd6f125ca7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9ec3fbcd6f125ca7)]
    #[bench::space_run(args = (8usize), setup = setup_native_9ec3fbcd6f125ca7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9ec3fbcd6f125ca7)]
    #[bench::alternating(args = (10usize), setup = setup_native_9ec3fbcd6f125ca7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9ec3fbcd6f125ca7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9ec3fbcd6f125ca7)]
    fn native_9ec3fbcd6f125ca7(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9ec3fbcd6f125ca7"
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
                criterion::BenchmarkId::new(NATIVE_515CD5C6939BCDC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_515cd5c6939bcdc8(regime);
                    bencher.iter(|| native_515cd5c6939bcdc8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F202C2036D4DA20D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f202c2036d4da20d(regime);
                    bencher.iter(|| native_f202c2036d4da20d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_33D68C5B2CBC92B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_33d68c5b2cbc92b6(regime);
                    bencher.iter(|| native_33d68c5b2cbc92b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9D562A7D8F647E34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9d562a7d8f647e34(regime);
                    bencher.iter(|| native_9d562a7d8f647e34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1C6FB1609CA5133.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1c6fb1609ca5133(regime);
                    bencher.iter(|| native_b1c6fb1609ca5133(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BC503F6752CB9C29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bc503f6752cb9c29(regime);
                    bencher.iter(|| native_bc503f6752cb9c29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_98D93692E6878C6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_98d93692e6878c6a(regime);
                    bencher.iter(|| native_98d93692e6878c6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3ACB475448281440.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3acb475448281440(regime);
                    bencher.iter(|| native_3acb475448281440(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_78431536D7ADA25D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_78431536d7ada25d(regime);
                    bencher.iter(|| native_78431536d7ada25d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8110108DE8A46EFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8110108de8a46efa(regime);
                    bencher.iter(|| native_8110108de8a46efa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5EA12B9DBFBE0F25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ea12b9dbfbe0f25(regime);
                    bencher.iter(|| native_5ea12b9dbfbe0f25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5197E2D495702F77.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5197e2d495702f77(regime);
                    bencher.iter(|| native_5197e2d495702f77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0CF804D0A3EB864E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0cf804d0a3eb864e(regime);
                    bencher.iter(|| native_0cf804d0a3eb864e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DAC90651E4FBF07D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dac90651e4fbf07d(regime);
                    bencher.iter(|| native_dac90651e4fbf07d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8A14566AE3AFE837.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8a14566ae3afe837(regime);
                    bencher.iter(|| native_8a14566ae3afe837(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_43CDA01430E80A33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_43cda01430e80a33(regime);
                    bencher.iter(|| native_43cda01430e80a33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4664A18AFF6CDA58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4664a18aff6cda58(regime);
                    bencher.iter(|| native_4664a18aff6cda58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3419FAD59CFCFDF0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3419fad59cfcfdf0(regime);
                    bencher.iter(|| native_3419fad59cfcfdf0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AE2F9B3CC801F1CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ae2f9b3cc801f1cc(regime);
                    bencher.iter(|| native_ae2f9b3cc801f1cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8F9F5E15221F081F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8f9f5e15221f081f(regime);
                    bencher.iter(|| native_8f9f5e15221f081f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F19ECF6AFAE570F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f19ecf6afae570f5(regime);
                    bencher.iter(|| native_f19ecf6afae570f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4AA4326967AA06A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4aa4326967aa06a8(regime);
                    bencher.iter(|| native_4aa4326967aa06a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C004773E4E66076E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c004773e4e66076e(regime);
                    bencher.iter(|| native_c004773e4e66076e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_97098887D72152DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_97098887d72152dc(regime);
                    bencher.iter(|| native_97098887d72152dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1B1C6D6FB961636A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1b1c6d6fb961636a(regime);
                    bencher.iter(|| native_1b1c6d6fb961636a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0F4058497F90ACD8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0f4058497f90acd8(regime);
                    bencher.iter(|| native_0f4058497f90acd8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_96D5366D1372E3CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_96d5366d1372e3cc(regime);
                    bencher.iter(|| native_96d5366d1372e3cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D9E7A3F152E53BF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d9e7a3f152e53bf9(regime);
                    bencher.iter(|| native_d9e7a3f152e53bf9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CD1D7CDDC1E0F024.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cd1d7cddc1e0f024(regime);
                    bencher.iter(|| native_cd1d7cddc1e0f024(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_10AB1FCE17ECA755.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_10ab1fce17eca755(regime);
                    bencher.iter(|| native_10ab1fce17eca755(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D10593748A1337E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d10593748a1337e5(regime);
                    bencher.iter(|| native_d10593748a1337e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9EC3FBCD6F125CA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9ec3fbcd6f125ca7(regime);
                    bencher.iter(|| native_9ec3fbcd6f125ca7(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_515CD5C6939BCDC8 , NATIVE_F202C2036D4DA20D , NATIVE_33D68C5B2CBC92B6 , NATIVE_9D562A7D8F647E34 , NATIVE_B1C6FB1609CA5133 , NATIVE_BC503F6752CB9C29 , NATIVE_98D93692E6878C6A , NATIVE_3ACB475448281440 , NATIVE_78431536D7ADA25D , NATIVE_8110108DE8A46EFA , NATIVE_5EA12B9DBFBE0F25 , NATIVE_5197E2D495702F77 , NATIVE_0CF804D0A3EB864E , NATIVE_DAC90651E4FBF07D , NATIVE_8A14566AE3AFE837 , NATIVE_43CDA01430E80A33 , NATIVE_4664A18AFF6CDA58 , NATIVE_3419FAD59CFCFDF0 , NATIVE_AE2F9B3CC801F1CC , NATIVE_8F9F5E15221F081F , NATIVE_F19ECF6AFAE570F5 , NATIVE_4AA4326967AA06A8 , NATIVE_C004773E4E66076E , NATIVE_97098887D72152DC , NATIVE_1B1C6D6FB961636A , NATIVE_0F4058497F90ACD8 , NATIVE_96D5366D1372E3CC , NATIVE_D9E7A3F152E53BF9 , NATIVE_CD1D7CDDC1E0F024 , NATIVE_10AB1FCE17ECA755 , NATIVE_D10593748A1337E5 , NATIVE_9EC3FBCD6F125CA7] , } , } ,);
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
