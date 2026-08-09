//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_022";
regexity::regex!(
    Native0,
    "(?:Mobile|Tablet);.{0,200}(Firefox)/(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(?:Mobile|Tablet);.{0,200}(Firefox)/(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(?:protein|model)\\:\\s", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(?:protein|model)\\:\\s", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(\\s|\\x{3164}|\\x{1160})+", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(\\s|\\x{3164}|\\x{1160})+", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(\\p{Ll}+.*\\p{Lu})|(\\p{Lu}+.*\\p{Ll})",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(\\p{Ll}+.*\\p{Lu})|(\\p{Lu}+.*\\p{Ll})",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(\\(.*)|(\\s/.*)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(\\(.*)|(\\s/.*)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(;\\s?q=[0-9\\.]+)|\\s", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(;\\s?q=[0-9\\.]+)|\\s", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(;\\s?q=.+)|\\s", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(;\\s?q=.+)|\\s", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(?<chinese>[\\p{Han}。,、“”《》…\\.:?!;()]+)|([^\\p{Han}]+)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(?<chinese>[\\p{Han}。,、“”《》…\\.:?!;()]+)|([^\\p{Han}]+)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "([^.\\[\\]]+)|\\[([^\\[\\]]+)\\]", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "([^.\\[\\]]+)|\\[([^\\[\\]]+)\\]", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(?:([Cc]askroom)/(cask)|([Hh]omebrew)/(?:homebrew-)?(cask|cask-[\\w-]+))",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(?:([Cc]askroom)/(cask)|([Hh]omebrew)/(?:homebrew-)?(cask|cask-[\\w-]+))",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(?i:nested\\.baz)|(?-mix:nested\\.qux)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(?i:nested\\.baz)|(?-mix:nested\\.qux)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[A-Za-z].*\\d|\\d.*[A-Za-z]", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[A-Za-z].*\\d|\\d.*[A-Za-z]", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "\\w+\\(.*\\)|CURRENT_TIME|CURRENT_DATE|CURRENT_TIMESTAMP|\\|\\|",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "\\w+\\(.*\\)|CURRENT_TIME|CURRENT_DATE|CURRENT_TIMESTAMP|\\|\\|",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "[\\x80-\\xFF][\\x80-\\xBF]*|\\x1A",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "[\\x80-\\xFF][\\x80-\\xBF]*|\\x1A", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\d\\.\\d\\.\\d+|\\d{3}", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\d\\.\\d\\.\\d+|\\d{3}", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\*(.*?)\\*|<(.*?)>", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\*(.*?)\\*|<(.*?)>", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\{\\{(.*?)\\}\\}|\\{%-?(.*?)-?%\\}",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\\{\\{(.*?)\\}\\}|\\{%-?(.*?)-?%\\}",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "@interface\\s+\\w*|@\\s*\\w+", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "@interface\\s+\\w*|@\\s*\\w+", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(?: \\d+ | %[mfFlcCedrpPs] )", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(?: \\d+ | %[mfFlcCedrpPs] )", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\[url.+\\]|://|www\\.", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\[url.+\\]|://|www\\.", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "Microsoft Outlook 14\\.\\d+\\.\\d+|MSOffice 14",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "Microsoft Outlook 14\\.\\d+\\.\\d+|MSOffice 14",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "Microsoft Office Outlook 12\\.\\d+\\.\\d+|MSOffice 12",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "Microsoft Office Outlook 12\\.\\d+\\.\\d+|MSOffice 12",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "'.*?'|\".*?\"|\\\\.*?\\\\", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "'.*?'|\".*?\"|\\\\.*?\\\\", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "<[^>]*|[^<]+", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "<[^>]*|[^<]+", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\"[^\"]*\"|'[^']*'", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\"[^\"]*\"|'[^']*'", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "'[^']*'|\"[^\"]*\"", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "'[^']*'|\"[^\"]*\"", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "(?:\"[^\"]*\"|'[^']*')", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "(?:\"[^\"]*\"|'[^']*')", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "(?:--.*\\n)|/\\*(?:[^*]|\\*[^/])*\\*/",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "(?:--.*\\n)|/\\*(?:[^*]|\\*[^/])*\\*/",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "Microsoft Outlook (?:Mail )?16\\.\\d+\\.\\d+|MSOffice 16",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "Microsoft Outlook (?:Mail )?16\\.\\d+\\.\\d+|MSOffice 16",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "vue\\.\\w.+.js|vue\\-\\w.+.js", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "vue\\.\\w.+.js|vue\\-\\w.+.js", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "[\0-\u{8}\u{b}-\u{1f}\u{7f}]|Â[\u{80}-\u{9f}]",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "[\0-\u{8}\u{b}-\u{1f}\u{7f}]|Â[\u{80}-\u{9f}]",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "[^\\.\\-]+|[\\.\\-]+", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "[^\\.\\-]+|[\\.\\-]+", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 915usize,
        id: "6d60e8c1c43158e1",
        pattern: "(?:Mobile|Tablet);.{0,200}(Firefox)/(\\d+)\\.(\\d+)",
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
        index: 1109usize,
        id: "e41c5edcf124bc88",
        pattern: "(?:protein|model)\\:\\s",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/Genewise.pm",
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
        index: 2841usize,
        id: "0217161f418422cc",
        pattern: "(\\s|\\x{3164}|\\x{1160})+",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Support/Str.php",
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
        index: 2805usize,
        id: "cf5e1bbce3e48791",
        pattern: "(\\p{Ll}+.*\\p{Lu})|(\\p{Lu}+.*\\p{Ll})",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Validation/Rules/Password.php",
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
        index: 2592usize,
        id: "3a823e2c51431c13",
        pattern: "(\\(.*)|(\\s/.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/InsertEditColumn.php",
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
        index: 765usize,
        id: "8245bfbb290ea12b",
        pattern: "(;\\s?q=[0-9\\.]+)|\\s",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/User_agent.php",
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
        index: 764usize,
        id: "445e655b70892303",
        pattern: "(;\\s?q=.+)|\\s",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/User_agent.php",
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
        index: 1316usize,
        id: "aa306dc9bd22a614",
        pattern: "(?<chinese>[\\p{Han}。,、“”《》…\\.:?!;()]+)|([^\\p{Han}]+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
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
        index: 2475usize,
        id: "5e9f23f2fda971f7",
        pattern: "([^.\\[\\]]+)|\\[([^\\[\\]]+)\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/db/mssql/Schema.php",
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
        index: 863usize,
        id: "0536ce4804f92e3b",
        pattern: "(?:([Cc]askroom)/(cask)|([Hh]omebrew)/(?:homebrew-)?(cask|cask-[\\w-]+))",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/tap_constants.rb",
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
        index: 1614usize,
        id: "17349d517a85c5ea",
        pattern: "(?i:nested\\.baz)|(?-mix:nested\\.qux)",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activesupport/lib/active_support/parameter_filter.rb",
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
        index: 5593usize,
        id: "35bab939524b10df",
        pattern: "[A-Za-z].*\\d|\\d.*[A-Za-z]",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Elasticsearch/Product/SearchFieldConfig.php",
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
        index: 8391usize,
        id: "d53eb0d51e0758c5",
        pattern: "\\w+\\(.*\\)|CURRENT_TIME|CURRENT_DATE|CURRENT_TIMESTAMP|\\|\\|",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/connection_adapters/sqlite3_adapter.rb",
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
        index: 5842usize,
        id: "abc357d37f5f8e33",
        pattern: "[\\x80-\\xFF][\\x80-\\xBF]*|\\x1A",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Support/Str.php",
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
        index: 8044usize,
        id: "b6a60a099ab3904f",
        pattern: "\\d\\.\\d\\.\\d+|\\d{3}",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/app/models/email_log.rb",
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
        index: 6556usize,
        id: "3cc668ffe6367261",
        pattern: "\\*(.*?)\\*|<(.*?)>",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/cli/parser.rb",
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
        index: 8502usize,
        id: "5a4a095e61beea5f",
        pattern: "\\{\\{(.*?)\\}\\}|\\{%-?(.*?)-?%\\}",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Security.php",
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
        index: 4570usize,
        id: "5e272a1080375e1c",
        pattern: "@interface\\s+\\w*|@\\s*\\w+",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/georgewfraser/java-language-server/blob/58daaa29a0e2fe22764283607da6801cf8b493b9/lib/java.tmLanguage.json",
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
        index: 836usize,
        id: "4f62413f06891384",
        pattern: "(?: \\d+ | %[mfFlcCedrpPs] )",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Command.pm",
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
        index: 7459usize,
        id: "31223be8b3f1e0a0",
        pattern: "\\[url.+\\]|://|www\\.",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/helpers/text_helper.php",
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
        index: 4974usize,
        id: "57205d412dee14c6",
        pattern: "Microsoft Outlook 14\\.\\d+\\.\\d+|MSOffice 14",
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
        index: 4972usize,
        id: "af10fff08cb92334",
        pattern: "Microsoft Office Outlook 12\\.\\d+\\.\\d+|MSOffice 12",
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
        index: 475usize,
        id: "0eaa53e53d1536c2",
        pattern: "'.*?'|\".*?\"|\\\\.*?\\\\",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/mvextensions/mvbasic/blob/eabc68942a32b6420b832145f2defdff4ed6dff9/Syntaxes/QM.tmLanguage.json",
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
        index: 4309usize,
        id: "cf93e9eca8a3c444",
        pattern: "<[^>]*|[^<]+",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionview/lib/action_view/helpers/text_helper.rb",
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
        index: 283usize,
        id: "341294caa6c8c056",
        pattern: "\"[^\"]*\"|'[^']*'",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/app/services/inline_uploads.rb",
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
        index: 481usize,
        id: "ac8e7dc3ca3808be",
        pattern: "'[^']*'|\"[^\"]*\"",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/database/drivers/odbc/odbc_driver.php",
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
        index: 840usize,
        id: "fb5522509d7a43c6",
        pattern: "(?:\"[^\"]*\"|'[^']*')",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/cask/cask_loader.rb",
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
        index: 870usize,
        id: "d76ad069394bf1e8",
        pattern: "(?:--.*\\n)|/\\*(?:[^*]|\\*[^/])*\\*/",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/connection_adapters/abstract_adapter.rb",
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
        index: 4973usize,
        id: "d3f026ecbedaa1b0",
        pattern: "Microsoft Outlook (?:Mail )?16\\.\\d+\\.\\d+|MSOffice 16",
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
        index: 13898usize,
        id: "1fcd8621b4285c92",
        pattern: "vue\\.\\w.+.js|vue\\-\\w.+.js",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/SitesManager/SiteContentDetection/VueJs.php",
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
        index: 5275usize,
        id: "7b552956d794d98f",
        pattern: "[\0-\u{8}\u{b}-\u{1f}\u{7f}]|Â[\u{80}-\u{9f}]",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Tui/Widget/Util/StringUtils.php",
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
        index: 5965usize,
        id: "cd88dba6a9883369",
        pattern: "[^\\.\\-]+|[\\.\\-]+",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/LocatableSeq.pm",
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
    fn setup_native_6d60e8c1c43158e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6D60E8C1C43158E1,
        GROUP_NAME,
        "count_pcre_mobile_tablet_0_200_6d60e8c1c43158e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6d60e8c1c43158e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6d60e8c1c43158e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6d60e8c1c43158e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6d60e8c1c43158e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6d60e8c1c43158e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6d60e8c1c43158e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6d60e8c1c43158e1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6d60e8c1c43158e1)]
    #[bench::space_run(args = (8usize), setup = setup_native_6d60e8c1c43158e1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6d60e8c1c43158e1)]
    #[bench::alternating(args = (10usize), setup = setup_native_6d60e8c1c43158e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6d60e8c1c43158e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6d60e8c1c43158e1)]
    fn native_6d60e8c1c43158e1(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6d60e8c1c43158e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6d60e8c1c43158e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6D60E8C1C43158E1,
        GROUP_NAME,
        "count_rust_mobile_tablet_0_200_6d60e8c1c43158e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6d60e8c1c43158e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6d60e8c1c43158e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6d60e8c1c43158e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6d60e8c1c43158e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6d60e8c1c43158e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6d60e8c1c43158e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6d60e8c1c43158e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6d60e8c1c43158e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6d60e8c1c43158e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6d60e8c1c43158e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6d60e8c1c43158e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6d60e8c1c43158e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6d60e8c1c43158e1)]
    fn rust_6d60e8c1c43158e1(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6d60e8c1c43158e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6d60e8c1c43158e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6D60E8C1C43158E1,
        GROUP_NAME,
        "count_rust_mobile_tablet_0_200_6d60e8c1c43158e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6d60e8c1c43158e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6d60e8c1c43158e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6d60e8c1c43158e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6d60e8c1c43158e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6d60e8c1c43158e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6d60e8c1c43158e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6d60e8c1c43158e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6d60e8c1c43158e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6d60e8c1c43158e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6d60e8c1c43158e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6d60e8c1c43158e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6d60e8c1c43158e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6d60e8c1c43158e1)]
    fn reference_6d60e8c1c43158e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6d60e8c1c43158e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e41c5edcf124bc88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E41C5EDCF124BC88,
        GROUP_NAME,
        "count_rust_protein_model_s_e41c5edcf124bc88"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e41c5edcf124bc88)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e41c5edcf124bc88)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e41c5edcf124bc88)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e41c5edcf124bc88)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e41c5edcf124bc88)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e41c5edcf124bc88)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e41c5edcf124bc88)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e41c5edcf124bc88)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e41c5edcf124bc88)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e41c5edcf124bc88)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e41c5edcf124bc88)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e41c5edcf124bc88)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e41c5edcf124bc88)]
    fn rust_e41c5edcf124bc88(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e41c5edcf124bc88"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e41c5edcf124bc88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E41C5EDCF124BC88,
        GROUP_NAME,
        "count_rust_protein_model_s_e41c5edcf124bc88"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e41c5edcf124bc88)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e41c5edcf124bc88)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e41c5edcf124bc88)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e41c5edcf124bc88)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e41c5edcf124bc88)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e41c5edcf124bc88)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e41c5edcf124bc88)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e41c5edcf124bc88)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e41c5edcf124bc88)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e41c5edcf124bc88)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e41c5edcf124bc88)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e41c5edcf124bc88)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e41c5edcf124bc88)]
    fn reference_e41c5edcf124bc88(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e41c5edcf124bc88"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0217161f418422cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0217161F418422CC,
        GROUP_NAME,
        "count_rust_s_x_3164_x_0217161f418422cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0217161f418422cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0217161f418422cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0217161f418422cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0217161f418422cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0217161f418422cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0217161f418422cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0217161f418422cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0217161f418422cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0217161f418422cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0217161f418422cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0217161f418422cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0217161f418422cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0217161f418422cc)]
    fn rust_0217161f418422cc(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0217161f418422cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0217161f418422cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0217161F418422CC,
        GROUP_NAME,
        "count_rust_s_x_3164_x_0217161f418422cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0217161f418422cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0217161f418422cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0217161f418422cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0217161f418422cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0217161f418422cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0217161f418422cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0217161f418422cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0217161f418422cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0217161f418422cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0217161f418422cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0217161f418422cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0217161f418422cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0217161f418422cc)]
    fn reference_0217161f418422cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0217161f418422cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf5e1bbce3e48791(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF5E1BBCE3E48791,
        GROUP_NAME,
        "count_pcre_p_ll_p_lu_cf5e1bbce3e48791"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf5e1bbce3e48791)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf5e1bbce3e48791)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf5e1bbce3e48791)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf5e1bbce3e48791)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf5e1bbce3e48791)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf5e1bbce3e48791)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf5e1bbce3e48791)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf5e1bbce3e48791)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf5e1bbce3e48791)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf5e1bbce3e48791)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf5e1bbce3e48791)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf5e1bbce3e48791)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf5e1bbce3e48791)]
    fn native_cf5e1bbce3e48791(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf5e1bbce3e48791"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf5e1bbce3e48791(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF5E1BBCE3E48791,
        GROUP_NAME,
        "count_rust_p_ll_p_lu_cf5e1bbce3e48791"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf5e1bbce3e48791)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf5e1bbce3e48791)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf5e1bbce3e48791)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf5e1bbce3e48791)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf5e1bbce3e48791)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf5e1bbce3e48791)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf5e1bbce3e48791)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf5e1bbce3e48791)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf5e1bbce3e48791)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf5e1bbce3e48791)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf5e1bbce3e48791)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf5e1bbce3e48791)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf5e1bbce3e48791)]
    fn rust_cf5e1bbce3e48791(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf5e1bbce3e48791"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf5e1bbce3e48791(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF5E1BBCE3E48791,
        GROUP_NAME,
        "count_rust_p_ll_p_lu_cf5e1bbce3e48791"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf5e1bbce3e48791)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf5e1bbce3e48791)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf5e1bbce3e48791)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf5e1bbce3e48791)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf5e1bbce3e48791)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf5e1bbce3e48791)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf5e1bbce3e48791)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf5e1bbce3e48791)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf5e1bbce3e48791)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf5e1bbce3e48791)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf5e1bbce3e48791)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf5e1bbce3e48791)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf5e1bbce3e48791)]
    fn reference_cf5e1bbce3e48791(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf5e1bbce3e48791"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3a823e2c51431c13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_3A823E2C51431C13, GROUP_NAME, "count_pcre_s_3a823e2c51431c13")]
    #[bench::empty(args = (0usize), setup = setup_native_3a823e2c51431c13)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3a823e2c51431c13)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3a823e2c51431c13)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3a823e2c51431c13)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3a823e2c51431c13)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3a823e2c51431c13)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3a823e2c51431c13)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3a823e2c51431c13)]
    #[bench::space_run(args = (8usize), setup = setup_native_3a823e2c51431c13)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3a823e2c51431c13)]
    #[bench::alternating(args = (10usize), setup = setup_native_3a823e2c51431c13)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3a823e2c51431c13)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3a823e2c51431c13)]
    fn native_3a823e2c51431c13(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3a823e2c51431c13"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a823e2c51431c13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3A823E2C51431C13, GROUP_NAME, "count_rust_s_3a823e2c51431c13")]
    #[bench::empty(args = (0usize), setup = setup_rust_3a823e2c51431c13)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a823e2c51431c13)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a823e2c51431c13)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a823e2c51431c13)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a823e2c51431c13)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a823e2c51431c13)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a823e2c51431c13)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a823e2c51431c13)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a823e2c51431c13)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a823e2c51431c13)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a823e2c51431c13)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a823e2c51431c13)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a823e2c51431c13)]
    fn rust_3a823e2c51431c13(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a823e2c51431c13"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a823e2c51431c13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A823E2C51431C13,
        GROUP_NAME,
        "count_rust_s_3a823e2c51431c13"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a823e2c51431c13)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a823e2c51431c13)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a823e2c51431c13)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a823e2c51431c13)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a823e2c51431c13)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a823e2c51431c13)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a823e2c51431c13)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a823e2c51431c13)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a823e2c51431c13)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a823e2c51431c13)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a823e2c51431c13)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a823e2c51431c13)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a823e2c51431c13)]
    fn reference_3a823e2c51431c13(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a823e2c51431c13"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8245bfbb290ea12b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8245BFBB290EA12B,
        GROUP_NAME,
        "count_pcre_s_q_0_9_8245bfbb290ea12b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8245bfbb290ea12b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8245bfbb290ea12b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8245bfbb290ea12b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8245bfbb290ea12b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8245bfbb290ea12b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8245bfbb290ea12b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8245bfbb290ea12b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8245bfbb290ea12b)]
    #[bench::space_run(args = (8usize), setup = setup_native_8245bfbb290ea12b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8245bfbb290ea12b)]
    #[bench::alternating(args = (10usize), setup = setup_native_8245bfbb290ea12b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8245bfbb290ea12b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8245bfbb290ea12b)]
    fn native_8245bfbb290ea12b(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8245bfbb290ea12b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8245bfbb290ea12b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8245BFBB290EA12B,
        GROUP_NAME,
        "count_rust_s_q_0_9_8245bfbb290ea12b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8245bfbb290ea12b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8245bfbb290ea12b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8245bfbb290ea12b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8245bfbb290ea12b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8245bfbb290ea12b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8245bfbb290ea12b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8245bfbb290ea12b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8245bfbb290ea12b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8245bfbb290ea12b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8245bfbb290ea12b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8245bfbb290ea12b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8245bfbb290ea12b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8245bfbb290ea12b)]
    fn rust_8245bfbb290ea12b(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8245bfbb290ea12b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8245bfbb290ea12b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8245BFBB290EA12B,
        GROUP_NAME,
        "count_rust_s_q_0_9_8245bfbb290ea12b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8245bfbb290ea12b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8245bfbb290ea12b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8245bfbb290ea12b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8245bfbb290ea12b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8245bfbb290ea12b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8245bfbb290ea12b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8245bfbb290ea12b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8245bfbb290ea12b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8245bfbb290ea12b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8245bfbb290ea12b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8245bfbb290ea12b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8245bfbb290ea12b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8245bfbb290ea12b)]
    fn reference_8245bfbb290ea12b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8245bfbb290ea12b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_445e655b70892303(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_445E655B70892303,
        GROUP_NAME,
        "count_pcre_s_q_s_445e655b70892303"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_445e655b70892303)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_445e655b70892303)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_445e655b70892303)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_445e655b70892303)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_445e655b70892303)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_445e655b70892303)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_445e655b70892303)]
    #[bench::zero_run(args = (7usize), setup = setup_native_445e655b70892303)]
    #[bench::space_run(args = (8usize), setup = setup_native_445e655b70892303)]
    #[bench::newline_run(args = (9usize), setup = setup_native_445e655b70892303)]
    #[bench::alternating(args = (10usize), setup = setup_native_445e655b70892303)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_445e655b70892303)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_445e655b70892303)]
    fn native_445e655b70892303(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_445e655b70892303"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_445e655b70892303(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_445E655B70892303, GROUP_NAME, "count_rust_s_q_s_445e655b70892303")]
    #[bench::empty(args = (0usize), setup = setup_rust_445e655b70892303)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_445e655b70892303)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_445e655b70892303)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_445e655b70892303)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_445e655b70892303)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_445e655b70892303)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_445e655b70892303)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_445e655b70892303)]
    #[bench::space_run(args = (8usize), setup = setup_rust_445e655b70892303)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_445e655b70892303)]
    #[bench::alternating(args = (10usize), setup = setup_rust_445e655b70892303)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_445e655b70892303)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_445e655b70892303)]
    fn rust_445e655b70892303(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_445e655b70892303"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_445e655b70892303(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_445E655B70892303,
        GROUP_NAME,
        "count_rust_s_q_s_445e655b70892303"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_445e655b70892303)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_445e655b70892303)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_445e655b70892303)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_445e655b70892303)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_445e655b70892303)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_445e655b70892303)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_445e655b70892303)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_445e655b70892303)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_445e655b70892303)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_445e655b70892303)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_445e655b70892303)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_445e655b70892303)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_445e655b70892303)]
    fn reference_445e655b70892303(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_445e655b70892303"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aa306dc9bd22a614(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AA306DC9BD22A614,
        GROUP_NAME,
        "count_pcre_chinese_p_han_p_aa306dc9bd22a614"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aa306dc9bd22a614)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aa306dc9bd22a614)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aa306dc9bd22a614)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aa306dc9bd22a614)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aa306dc9bd22a614)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aa306dc9bd22a614)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aa306dc9bd22a614)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aa306dc9bd22a614)]
    #[bench::space_run(args = (8usize), setup = setup_native_aa306dc9bd22a614)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aa306dc9bd22a614)]
    #[bench::alternating(args = (10usize), setup = setup_native_aa306dc9bd22a614)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aa306dc9bd22a614)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aa306dc9bd22a614)]
    fn native_aa306dc9bd22a614(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aa306dc9bd22a614"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aa306dc9bd22a614(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AA306DC9BD22A614,
        GROUP_NAME,
        "count_rust_chinese_p_han_p_aa306dc9bd22a614"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aa306dc9bd22a614)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aa306dc9bd22a614)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aa306dc9bd22a614)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aa306dc9bd22a614)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aa306dc9bd22a614)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aa306dc9bd22a614)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aa306dc9bd22a614)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aa306dc9bd22a614)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aa306dc9bd22a614)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aa306dc9bd22a614)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aa306dc9bd22a614)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aa306dc9bd22a614)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aa306dc9bd22a614)]
    fn rust_aa306dc9bd22a614(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aa306dc9bd22a614"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa306dc9bd22a614(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA306DC9BD22A614,
        GROUP_NAME,
        "count_rust_chinese_p_han_p_aa306dc9bd22a614"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa306dc9bd22a614)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa306dc9bd22a614)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa306dc9bd22a614)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa306dc9bd22a614)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa306dc9bd22a614)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa306dc9bd22a614)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa306dc9bd22a614)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa306dc9bd22a614)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa306dc9bd22a614)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa306dc9bd22a614)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa306dc9bd22a614)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa306dc9bd22a614)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa306dc9bd22a614)]
    fn reference_aa306dc9bd22a614(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa306dc9bd22a614"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5e9f23f2fda971f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5E9F23F2FDA971F7,
        GROUP_NAME,
        "count_pcre_pattern_5e9f23f2fda971f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5e9f23f2fda971f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e9f23f2fda971f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e9f23f2fda971f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e9f23f2fda971f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e9f23f2fda971f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e9f23f2fda971f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e9f23f2fda971f7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e9f23f2fda971f7)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e9f23f2fda971f7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e9f23f2fda971f7)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e9f23f2fda971f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e9f23f2fda971f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e9f23f2fda971f7)]
    fn native_5e9f23f2fda971f7(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e9f23f2fda971f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e9f23f2fda971f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E9F23F2FDA971F7,
        GROUP_NAME,
        "count_rust_pattern_5e9f23f2fda971f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e9f23f2fda971f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e9f23f2fda971f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e9f23f2fda971f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e9f23f2fda971f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e9f23f2fda971f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e9f23f2fda971f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e9f23f2fda971f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e9f23f2fda971f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e9f23f2fda971f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e9f23f2fda971f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e9f23f2fda971f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e9f23f2fda971f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e9f23f2fda971f7)]
    fn rust_5e9f23f2fda971f7(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e9f23f2fda971f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e9f23f2fda971f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E9F23F2FDA971F7,
        GROUP_NAME,
        "count_rust_pattern_5e9f23f2fda971f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e9f23f2fda971f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e9f23f2fda971f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e9f23f2fda971f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e9f23f2fda971f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e9f23f2fda971f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e9f23f2fda971f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e9f23f2fda971f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e9f23f2fda971f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e9f23f2fda971f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e9f23f2fda971f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e9f23f2fda971f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e9f23f2fda971f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e9f23f2fda971f7)]
    fn reference_5e9f23f2fda971f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e9f23f2fda971f7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0536ce4804f92e3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0536CE4804F92E3B,
        GROUP_NAME,
        "count_pcre_cc_askroom_cask_hh_0536ce4804f92e3b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0536ce4804f92e3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0536ce4804f92e3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0536ce4804f92e3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0536ce4804f92e3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0536ce4804f92e3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0536ce4804f92e3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0536ce4804f92e3b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0536ce4804f92e3b)]
    #[bench::space_run(args = (8usize), setup = setup_native_0536ce4804f92e3b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0536ce4804f92e3b)]
    #[bench::alternating(args = (10usize), setup = setup_native_0536ce4804f92e3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0536ce4804f92e3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0536ce4804f92e3b)]
    fn native_0536ce4804f92e3b(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0536ce4804f92e3b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0536ce4804f92e3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0536CE4804F92E3B,
        GROUP_NAME,
        "count_rust_cc_askroom_cask_hh_0536ce4804f92e3b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0536ce4804f92e3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0536ce4804f92e3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0536ce4804f92e3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0536ce4804f92e3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0536ce4804f92e3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0536ce4804f92e3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0536ce4804f92e3b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0536ce4804f92e3b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0536ce4804f92e3b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0536ce4804f92e3b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0536ce4804f92e3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0536ce4804f92e3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0536ce4804f92e3b)]
    fn rust_0536ce4804f92e3b(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0536ce4804f92e3b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0536ce4804f92e3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0536CE4804F92E3B,
        GROUP_NAME,
        "count_rust_cc_askroom_cask_hh_0536ce4804f92e3b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0536ce4804f92e3b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0536ce4804f92e3b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0536ce4804f92e3b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0536ce4804f92e3b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0536ce4804f92e3b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0536ce4804f92e3b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0536ce4804f92e3b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0536ce4804f92e3b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0536ce4804f92e3b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0536ce4804f92e3b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0536ce4804f92e3b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0536ce4804f92e3b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0536ce4804f92e3b)]
    fn reference_0536ce4804f92e3b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0536ce4804f92e3b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17349d517a85c5ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_17349D517A85C5EA,
        GROUP_NAME,
        "count_rust_i_nested_baz_mix_17349d517a85c5ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_17349d517a85c5ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17349d517a85c5ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17349d517a85c5ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17349d517a85c5ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17349d517a85c5ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17349d517a85c5ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17349d517a85c5ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17349d517a85c5ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17349d517a85c5ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17349d517a85c5ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17349d517a85c5ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17349d517a85c5ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17349d517a85c5ea)]
    fn rust_17349d517a85c5ea(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17349d517a85c5ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17349d517a85c5ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17349D517A85C5EA,
        GROUP_NAME,
        "count_rust_i_nested_baz_mix_17349d517a85c5ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17349d517a85c5ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17349d517a85c5ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17349d517a85c5ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17349d517a85c5ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17349d517a85c5ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17349d517a85c5ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17349d517a85c5ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17349d517a85c5ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17349d517a85c5ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17349d517a85c5ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17349d517a85c5ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17349d517a85c5ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17349d517a85c5ea)]
    fn reference_17349d517a85c5ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17349d517a85c5ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35bab939524b10df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_35BAB939524B10DF,
        GROUP_NAME,
        "count_rust_a_za_z_d_35bab939524b10df"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_35bab939524b10df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35bab939524b10df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35bab939524b10df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35bab939524b10df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35bab939524b10df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35bab939524b10df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35bab939524b10df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35bab939524b10df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35bab939524b10df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35bab939524b10df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35bab939524b10df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35bab939524b10df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35bab939524b10df)]
    fn rust_35bab939524b10df(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35bab939524b10df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35bab939524b10df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35BAB939524B10DF,
        GROUP_NAME,
        "count_rust_a_za_z_d_35bab939524b10df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35bab939524b10df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35bab939524b10df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35bab939524b10df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35bab939524b10df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35bab939524b10df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35bab939524b10df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35bab939524b10df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35bab939524b10df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35bab939524b10df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35bab939524b10df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35bab939524b10df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35bab939524b10df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35bab939524b10df)]
    fn reference_35bab939524b10df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35bab939524b10df"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d53eb0d51e0758c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D53EB0D51E0758C5,
        GROUP_NAME,
        "count_rust_w_current_time_current_d53eb0d51e0758c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d53eb0d51e0758c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d53eb0d51e0758c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d53eb0d51e0758c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d53eb0d51e0758c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d53eb0d51e0758c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d53eb0d51e0758c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d53eb0d51e0758c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d53eb0d51e0758c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d53eb0d51e0758c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d53eb0d51e0758c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d53eb0d51e0758c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d53eb0d51e0758c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d53eb0d51e0758c5)]
    fn rust_d53eb0d51e0758c5(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d53eb0d51e0758c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d53eb0d51e0758c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D53EB0D51E0758C5,
        GROUP_NAME,
        "count_rust_w_current_time_current_d53eb0d51e0758c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d53eb0d51e0758c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d53eb0d51e0758c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d53eb0d51e0758c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d53eb0d51e0758c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d53eb0d51e0758c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d53eb0d51e0758c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d53eb0d51e0758c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d53eb0d51e0758c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d53eb0d51e0758c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d53eb0d51e0758c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d53eb0d51e0758c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d53eb0d51e0758c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d53eb0d51e0758c5)]
    fn reference_d53eb0d51e0758c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d53eb0d51e0758c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_abc357d37f5f8e33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ABC357D37F5F8E33,
        GROUP_NAME,
        "count_rust_x80_xff_x80_xbf_abc357d37f5f8e33"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_abc357d37f5f8e33)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_abc357d37f5f8e33)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_abc357d37f5f8e33)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_abc357d37f5f8e33)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_abc357d37f5f8e33)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_abc357d37f5f8e33)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_abc357d37f5f8e33)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_abc357d37f5f8e33)]
    #[bench::space_run(args = (8usize), setup = setup_rust_abc357d37f5f8e33)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_abc357d37f5f8e33)]
    #[bench::alternating(args = (10usize), setup = setup_rust_abc357d37f5f8e33)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_abc357d37f5f8e33)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_abc357d37f5f8e33)]
    fn rust_abc357d37f5f8e33(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_abc357d37f5f8e33"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_abc357d37f5f8e33(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ABC357D37F5F8E33,
        GROUP_NAME,
        "count_rust_x80_xff_x80_xbf_abc357d37f5f8e33"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_abc357d37f5f8e33)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_abc357d37f5f8e33)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_abc357d37f5f8e33)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_abc357d37f5f8e33)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_abc357d37f5f8e33)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_abc357d37f5f8e33)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_abc357d37f5f8e33)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_abc357d37f5f8e33)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_abc357d37f5f8e33)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_abc357d37f5f8e33)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_abc357d37f5f8e33)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_abc357d37f5f8e33)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_abc357d37f5f8e33)]
    fn reference_abc357d37f5f8e33(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_abc357d37f5f8e33"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b6a60a099ab3904f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B6A60A099AB3904F,
        GROUP_NAME,
        "count_rust_d_d_d_d_b6a60a099ab3904f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b6a60a099ab3904f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b6a60a099ab3904f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b6a60a099ab3904f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b6a60a099ab3904f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b6a60a099ab3904f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b6a60a099ab3904f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b6a60a099ab3904f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b6a60a099ab3904f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b6a60a099ab3904f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b6a60a099ab3904f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b6a60a099ab3904f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b6a60a099ab3904f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b6a60a099ab3904f)]
    fn rust_b6a60a099ab3904f(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b6a60a099ab3904f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6a60a099ab3904f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6A60A099AB3904F,
        GROUP_NAME,
        "count_rust_d_d_d_d_b6a60a099ab3904f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6a60a099ab3904f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6a60a099ab3904f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6a60a099ab3904f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6a60a099ab3904f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6a60a099ab3904f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6a60a099ab3904f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6a60a099ab3904f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6a60a099ab3904f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6a60a099ab3904f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6a60a099ab3904f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6a60a099ab3904f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6a60a099ab3904f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6a60a099ab3904f)]
    fn reference_b6a60a099ab3904f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6a60a099ab3904f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3cc668ffe6367261(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3CC668FFE6367261,
        GROUP_NAME,
        "count_pcre_pattern_3cc668ffe6367261"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3cc668ffe6367261)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3cc668ffe6367261)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3cc668ffe6367261)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3cc668ffe6367261)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3cc668ffe6367261)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3cc668ffe6367261)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3cc668ffe6367261)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3cc668ffe6367261)]
    #[bench::space_run(args = (8usize), setup = setup_native_3cc668ffe6367261)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3cc668ffe6367261)]
    #[bench::alternating(args = (10usize), setup = setup_native_3cc668ffe6367261)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3cc668ffe6367261)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3cc668ffe6367261)]
    fn native_3cc668ffe6367261(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3cc668ffe6367261"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3cc668ffe6367261(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3CC668FFE6367261,
        GROUP_NAME,
        "count_rust_pattern_3cc668ffe6367261"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3cc668ffe6367261)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3cc668ffe6367261)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3cc668ffe6367261)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3cc668ffe6367261)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3cc668ffe6367261)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3cc668ffe6367261)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3cc668ffe6367261)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3cc668ffe6367261)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3cc668ffe6367261)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3cc668ffe6367261)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3cc668ffe6367261)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3cc668ffe6367261)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3cc668ffe6367261)]
    fn rust_3cc668ffe6367261(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3cc668ffe6367261"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3cc668ffe6367261(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3CC668FFE6367261,
        GROUP_NAME,
        "count_rust_pattern_3cc668ffe6367261"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3cc668ffe6367261)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3cc668ffe6367261)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3cc668ffe6367261)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3cc668ffe6367261)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3cc668ffe6367261)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3cc668ffe6367261)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3cc668ffe6367261)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3cc668ffe6367261)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3cc668ffe6367261)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3cc668ffe6367261)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3cc668ffe6367261)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3cc668ffe6367261)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3cc668ffe6367261)]
    fn reference_3cc668ffe6367261(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3cc668ffe6367261"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5a4a095e61beea5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5A4A095E61BEEA5F,
        GROUP_NAME,
        "count_pcre_pattern_5a4a095e61beea5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5a4a095e61beea5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5a4a095e61beea5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5a4a095e61beea5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5a4a095e61beea5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5a4a095e61beea5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5a4a095e61beea5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5a4a095e61beea5f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5a4a095e61beea5f)]
    #[bench::space_run(args = (8usize), setup = setup_native_5a4a095e61beea5f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5a4a095e61beea5f)]
    #[bench::alternating(args = (10usize), setup = setup_native_5a4a095e61beea5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5a4a095e61beea5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5a4a095e61beea5f)]
    fn native_5a4a095e61beea5f(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5a4a095e61beea5f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a4a095e61beea5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5A4A095E61BEEA5F,
        GROUP_NAME,
        "count_rust_pattern_5a4a095e61beea5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5a4a095e61beea5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a4a095e61beea5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a4a095e61beea5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a4a095e61beea5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a4a095e61beea5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a4a095e61beea5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a4a095e61beea5f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a4a095e61beea5f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a4a095e61beea5f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a4a095e61beea5f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a4a095e61beea5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a4a095e61beea5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a4a095e61beea5f)]
    fn rust_5a4a095e61beea5f(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a4a095e61beea5f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a4a095e61beea5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A4A095E61BEEA5F,
        GROUP_NAME,
        "count_rust_pattern_5a4a095e61beea5f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a4a095e61beea5f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a4a095e61beea5f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a4a095e61beea5f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a4a095e61beea5f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a4a095e61beea5f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a4a095e61beea5f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a4a095e61beea5f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a4a095e61beea5f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a4a095e61beea5f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a4a095e61beea5f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a4a095e61beea5f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a4a095e61beea5f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a4a095e61beea5f)]
    fn reference_5a4a095e61beea5f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a4a095e61beea5f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e272a1080375e1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E272A1080375E1C,
        GROUP_NAME,
        "count_rust_interface_s_w_s_5e272a1080375e1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e272a1080375e1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e272a1080375e1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e272a1080375e1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e272a1080375e1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e272a1080375e1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e272a1080375e1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e272a1080375e1c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e272a1080375e1c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e272a1080375e1c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e272a1080375e1c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e272a1080375e1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e272a1080375e1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e272a1080375e1c)]
    fn rust_5e272a1080375e1c(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e272a1080375e1c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e272a1080375e1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E272A1080375E1C,
        GROUP_NAME,
        "count_rust_interface_s_w_s_5e272a1080375e1c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e272a1080375e1c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e272a1080375e1c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e272a1080375e1c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e272a1080375e1c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e272a1080375e1c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e272a1080375e1c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e272a1080375e1c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e272a1080375e1c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e272a1080375e1c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e272a1080375e1c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e272a1080375e1c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e272a1080375e1c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e272a1080375e1c)]
    fn reference_5e272a1080375e1c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e272a1080375e1c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4f62413f06891384(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4F62413F06891384,
        GROUP_NAME,
        "count_rust_d_mfflccedrpps_4f62413f06891384"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4f62413f06891384)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4f62413f06891384)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4f62413f06891384)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4f62413f06891384)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4f62413f06891384)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4f62413f06891384)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4f62413f06891384)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4f62413f06891384)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4f62413f06891384)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4f62413f06891384)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4f62413f06891384)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4f62413f06891384)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4f62413f06891384)]
    fn rust_4f62413f06891384(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4f62413f06891384"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4f62413f06891384(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4F62413F06891384,
        GROUP_NAME,
        "count_rust_d_mfflccedrpps_4f62413f06891384"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4f62413f06891384)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4f62413f06891384)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4f62413f06891384)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4f62413f06891384)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4f62413f06891384)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4f62413f06891384)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4f62413f06891384)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4f62413f06891384)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4f62413f06891384)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4f62413f06891384)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4f62413f06891384)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4f62413f06891384)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4f62413f06891384)]
    fn reference_4f62413f06891384(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4f62413f06891384"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_31223be8b3f1e0a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_31223BE8B3F1E0A0,
        GROUP_NAME,
        "count_rust_url_www_31223be8b3f1e0a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_31223be8b3f1e0a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_31223be8b3f1e0a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_31223be8b3f1e0a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_31223be8b3f1e0a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_31223be8b3f1e0a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_31223be8b3f1e0a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_31223be8b3f1e0a0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_31223be8b3f1e0a0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_31223be8b3f1e0a0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_31223be8b3f1e0a0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_31223be8b3f1e0a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_31223be8b3f1e0a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_31223be8b3f1e0a0)]
    fn rust_31223be8b3f1e0a0(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_31223be8b3f1e0a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31223be8b3f1e0a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31223BE8B3F1E0A0,
        GROUP_NAME,
        "count_rust_url_www_31223be8b3f1e0a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31223be8b3f1e0a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31223be8b3f1e0a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31223be8b3f1e0a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31223be8b3f1e0a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31223be8b3f1e0a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31223be8b3f1e0a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31223be8b3f1e0a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31223be8b3f1e0a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31223be8b3f1e0a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31223be8b3f1e0a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31223be8b3f1e0a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31223be8b3f1e0a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31223be8b3f1e0a0)]
    fn reference_31223be8b3f1e0a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31223be8b3f1e0a0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_57205d412dee14c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_57205D412DEE14C6,
        GROUP_NAME,
        "count_rust_microsoft_outlook_14_d_57205d412dee14c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_57205d412dee14c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_57205d412dee14c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_57205d412dee14c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_57205d412dee14c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_57205d412dee14c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_57205d412dee14c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_57205d412dee14c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_57205d412dee14c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_57205d412dee14c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_57205d412dee14c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_57205d412dee14c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_57205d412dee14c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_57205d412dee14c6)]
    fn rust_57205d412dee14c6(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_57205d412dee14c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57205d412dee14c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57205D412DEE14C6,
        GROUP_NAME,
        "count_rust_microsoft_outlook_14_d_57205d412dee14c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57205d412dee14c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57205d412dee14c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57205d412dee14c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57205d412dee14c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57205d412dee14c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57205d412dee14c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57205d412dee14c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57205d412dee14c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57205d412dee14c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57205d412dee14c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57205d412dee14c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57205d412dee14c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57205d412dee14c6)]
    fn reference_57205d412dee14c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57205d412dee14c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af10fff08cb92334(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF10FFF08CB92334,
        GROUP_NAME,
        "count_rust_microsoft_office_outlook_12_af10fff08cb92334"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af10fff08cb92334)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af10fff08cb92334)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af10fff08cb92334)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af10fff08cb92334)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af10fff08cb92334)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af10fff08cb92334)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af10fff08cb92334)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af10fff08cb92334)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af10fff08cb92334)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af10fff08cb92334)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af10fff08cb92334)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af10fff08cb92334)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af10fff08cb92334)]
    fn rust_af10fff08cb92334(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af10fff08cb92334"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af10fff08cb92334(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF10FFF08CB92334,
        GROUP_NAME,
        "count_rust_microsoft_office_outlook_12_af10fff08cb92334"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af10fff08cb92334)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af10fff08cb92334)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af10fff08cb92334)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af10fff08cb92334)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af10fff08cb92334)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af10fff08cb92334)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af10fff08cb92334)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af10fff08cb92334)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af10fff08cb92334)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af10fff08cb92334)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af10fff08cb92334)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af10fff08cb92334)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af10fff08cb92334)]
    fn reference_af10fff08cb92334(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af10fff08cb92334"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0eaa53e53d1536c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0EAA53E53D1536C2,
        GROUP_NAME,
        "count_rust_pattern_0eaa53e53d1536c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0eaa53e53d1536c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0eaa53e53d1536c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0eaa53e53d1536c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0eaa53e53d1536c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0eaa53e53d1536c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0eaa53e53d1536c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0eaa53e53d1536c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0eaa53e53d1536c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0eaa53e53d1536c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0eaa53e53d1536c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0eaa53e53d1536c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0eaa53e53d1536c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0eaa53e53d1536c2)]
    fn rust_0eaa53e53d1536c2(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0eaa53e53d1536c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0eaa53e53d1536c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0EAA53E53D1536C2,
        GROUP_NAME,
        "count_rust_pattern_0eaa53e53d1536c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0eaa53e53d1536c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0eaa53e53d1536c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0eaa53e53d1536c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0eaa53e53d1536c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0eaa53e53d1536c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0eaa53e53d1536c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0eaa53e53d1536c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0eaa53e53d1536c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0eaa53e53d1536c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0eaa53e53d1536c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0eaa53e53d1536c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0eaa53e53d1536c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0eaa53e53d1536c2)]
    fn reference_0eaa53e53d1536c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0eaa53e53d1536c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf93e9eca8a3c444(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF93E9ECA8A3C444,
        GROUP_NAME,
        "count_rust_pattern_cf93e9eca8a3c444"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf93e9eca8a3c444)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf93e9eca8a3c444)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf93e9eca8a3c444)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf93e9eca8a3c444)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf93e9eca8a3c444)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf93e9eca8a3c444)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf93e9eca8a3c444)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf93e9eca8a3c444)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf93e9eca8a3c444)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf93e9eca8a3c444)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf93e9eca8a3c444)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf93e9eca8a3c444)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf93e9eca8a3c444)]
    fn rust_cf93e9eca8a3c444(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf93e9eca8a3c444"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf93e9eca8a3c444(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF93E9ECA8A3C444,
        GROUP_NAME,
        "count_rust_pattern_cf93e9eca8a3c444"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf93e9eca8a3c444)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf93e9eca8a3c444)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf93e9eca8a3c444)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf93e9eca8a3c444)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf93e9eca8a3c444)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf93e9eca8a3c444)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf93e9eca8a3c444)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf93e9eca8a3c444)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf93e9eca8a3c444)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf93e9eca8a3c444)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf93e9eca8a3c444)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf93e9eca8a3c444)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf93e9eca8a3c444)]
    fn reference_cf93e9eca8a3c444(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf93e9eca8a3c444"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_341294caa6c8c056(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_341294CAA6C8C056,
        GROUP_NAME,
        "count_rust_pattern_341294caa6c8c056"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_341294caa6c8c056)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_341294caa6c8c056)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_341294caa6c8c056)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_341294caa6c8c056)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_341294caa6c8c056)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_341294caa6c8c056)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_341294caa6c8c056)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_341294caa6c8c056)]
    #[bench::space_run(args = (8usize), setup = setup_rust_341294caa6c8c056)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_341294caa6c8c056)]
    #[bench::alternating(args = (10usize), setup = setup_rust_341294caa6c8c056)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_341294caa6c8c056)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_341294caa6c8c056)]
    fn rust_341294caa6c8c056(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_341294caa6c8c056"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_341294caa6c8c056(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_341294CAA6C8C056,
        GROUP_NAME,
        "count_rust_pattern_341294caa6c8c056"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_341294caa6c8c056)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_341294caa6c8c056)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_341294caa6c8c056)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_341294caa6c8c056)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_341294caa6c8c056)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_341294caa6c8c056)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_341294caa6c8c056)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_341294caa6c8c056)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_341294caa6c8c056)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_341294caa6c8c056)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_341294caa6c8c056)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_341294caa6c8c056)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_341294caa6c8c056)]
    fn reference_341294caa6c8c056(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_341294caa6c8c056"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ac8e7dc3ca3808be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AC8E7DC3CA3808BE,
        GROUP_NAME,
        "count_rust_pattern_ac8e7dc3ca3808be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ac8e7dc3ca3808be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac8e7dc3ca3808be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac8e7dc3ca3808be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac8e7dc3ca3808be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac8e7dc3ca3808be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac8e7dc3ca3808be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac8e7dc3ca3808be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac8e7dc3ca3808be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac8e7dc3ca3808be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac8e7dc3ca3808be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac8e7dc3ca3808be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac8e7dc3ca3808be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac8e7dc3ca3808be)]
    fn rust_ac8e7dc3ca3808be(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac8e7dc3ca3808be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac8e7dc3ca3808be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC8E7DC3CA3808BE,
        GROUP_NAME,
        "count_rust_pattern_ac8e7dc3ca3808be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac8e7dc3ca3808be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac8e7dc3ca3808be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac8e7dc3ca3808be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac8e7dc3ca3808be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac8e7dc3ca3808be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac8e7dc3ca3808be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac8e7dc3ca3808be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac8e7dc3ca3808be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac8e7dc3ca3808be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac8e7dc3ca3808be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac8e7dc3ca3808be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac8e7dc3ca3808be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac8e7dc3ca3808be)]
    fn reference_ac8e7dc3ca3808be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac8e7dc3ca3808be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb5522509d7a43c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB5522509D7A43C6,
        GROUP_NAME,
        "count_rust_pattern_fb5522509d7a43c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb5522509d7a43c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb5522509d7a43c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb5522509d7a43c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb5522509d7a43c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb5522509d7a43c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb5522509d7a43c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb5522509d7a43c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb5522509d7a43c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb5522509d7a43c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb5522509d7a43c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb5522509d7a43c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb5522509d7a43c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb5522509d7a43c6)]
    fn rust_fb5522509d7a43c6(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb5522509d7a43c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb5522509d7a43c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB5522509D7A43C6,
        GROUP_NAME,
        "count_rust_pattern_fb5522509d7a43c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb5522509d7a43c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb5522509d7a43c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb5522509d7a43c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb5522509d7a43c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb5522509d7a43c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb5522509d7a43c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb5522509d7a43c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb5522509d7a43c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb5522509d7a43c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb5522509d7a43c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb5522509d7a43c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb5522509d7a43c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb5522509d7a43c6)]
    fn reference_fb5522509d7a43c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb5522509d7a43c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d76ad069394bf1e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D76AD069394BF1E8, GROUP_NAME, "count_rust_n_d76ad069394bf1e8")]
    #[bench::empty(args = (0usize), setup = setup_rust_d76ad069394bf1e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d76ad069394bf1e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d76ad069394bf1e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d76ad069394bf1e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d76ad069394bf1e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d76ad069394bf1e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d76ad069394bf1e8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d76ad069394bf1e8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d76ad069394bf1e8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d76ad069394bf1e8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d76ad069394bf1e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d76ad069394bf1e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d76ad069394bf1e8)]
    fn rust_d76ad069394bf1e8(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d76ad069394bf1e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d76ad069394bf1e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D76AD069394BF1E8,
        GROUP_NAME,
        "count_rust_n_d76ad069394bf1e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d76ad069394bf1e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d76ad069394bf1e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d76ad069394bf1e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d76ad069394bf1e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d76ad069394bf1e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d76ad069394bf1e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d76ad069394bf1e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d76ad069394bf1e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d76ad069394bf1e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d76ad069394bf1e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d76ad069394bf1e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d76ad069394bf1e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d76ad069394bf1e8)]
    fn reference_d76ad069394bf1e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d76ad069394bf1e8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d3f026ecbedaa1b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D3F026ECBEDAA1B0,
        GROUP_NAME,
        "count_rust_microsoft_outlook_mail_16_d3f026ecbedaa1b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d3f026ecbedaa1b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d3f026ecbedaa1b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d3f026ecbedaa1b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d3f026ecbedaa1b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d3f026ecbedaa1b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d3f026ecbedaa1b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d3f026ecbedaa1b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d3f026ecbedaa1b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d3f026ecbedaa1b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d3f026ecbedaa1b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d3f026ecbedaa1b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d3f026ecbedaa1b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d3f026ecbedaa1b0)]
    fn rust_d3f026ecbedaa1b0(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d3f026ecbedaa1b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d3f026ecbedaa1b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D3F026ECBEDAA1B0,
        GROUP_NAME,
        "count_rust_microsoft_outlook_mail_16_d3f026ecbedaa1b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d3f026ecbedaa1b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d3f026ecbedaa1b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d3f026ecbedaa1b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d3f026ecbedaa1b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d3f026ecbedaa1b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d3f026ecbedaa1b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d3f026ecbedaa1b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d3f026ecbedaa1b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d3f026ecbedaa1b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d3f026ecbedaa1b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d3f026ecbedaa1b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d3f026ecbedaa1b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d3f026ecbedaa1b0)]
    fn reference_d3f026ecbedaa1b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d3f026ecbedaa1b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1fcd8621b4285c92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1FCD8621B4285C92,
        GROUP_NAME,
        "count_rust_vue_w_js_vue_1fcd8621b4285c92"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1fcd8621b4285c92)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1fcd8621b4285c92)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1fcd8621b4285c92)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1fcd8621b4285c92)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1fcd8621b4285c92)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1fcd8621b4285c92)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1fcd8621b4285c92)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1fcd8621b4285c92)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1fcd8621b4285c92)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1fcd8621b4285c92)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1fcd8621b4285c92)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1fcd8621b4285c92)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1fcd8621b4285c92)]
    fn rust_1fcd8621b4285c92(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1fcd8621b4285c92"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1fcd8621b4285c92(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1FCD8621B4285C92,
        GROUP_NAME,
        "count_rust_vue_w_js_vue_1fcd8621b4285c92"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1fcd8621b4285c92)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1fcd8621b4285c92)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1fcd8621b4285c92)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1fcd8621b4285c92)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1fcd8621b4285c92)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1fcd8621b4285c92)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1fcd8621b4285c92)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1fcd8621b4285c92)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1fcd8621b4285c92)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1fcd8621b4285c92)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1fcd8621b4285c92)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1fcd8621b4285c92)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1fcd8621b4285c92)]
    fn reference_1fcd8621b4285c92(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1fcd8621b4285c92"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b552956d794d98f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B552956D794D98F,
        GROUP_NAME,
        "count_rust_pattern_7b552956d794d98f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b552956d794d98f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b552956d794d98f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b552956d794d98f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b552956d794d98f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b552956d794d98f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b552956d794d98f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b552956d794d98f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b552956d794d98f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b552956d794d98f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b552956d794d98f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b552956d794d98f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b552956d794d98f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b552956d794d98f)]
    fn rust_7b552956d794d98f(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b552956d794d98f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b552956d794d98f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B552956D794D98F,
        GROUP_NAME,
        "count_rust_pattern_7b552956d794d98f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b552956d794d98f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b552956d794d98f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b552956d794d98f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b552956d794d98f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b552956d794d98f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b552956d794d98f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b552956d794d98f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b552956d794d98f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b552956d794d98f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b552956d794d98f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b552956d794d98f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b552956d794d98f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b552956d794d98f)]
    fn reference_7b552956d794d98f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b552956d794d98f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd88dba6a9883369(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CD88DBA6A9883369,
        GROUP_NAME,
        "count_rust_pattern_cd88dba6a9883369"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cd88dba6a9883369)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd88dba6a9883369)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd88dba6a9883369)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd88dba6a9883369)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd88dba6a9883369)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd88dba6a9883369)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd88dba6a9883369)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd88dba6a9883369)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd88dba6a9883369)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd88dba6a9883369)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd88dba6a9883369)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd88dba6a9883369)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd88dba6a9883369)]
    fn rust_cd88dba6a9883369(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd88dba6a9883369"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd88dba6a9883369(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD88DBA6A9883369,
        GROUP_NAME,
        "count_rust_pattern_cd88dba6a9883369"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd88dba6a9883369)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd88dba6a9883369)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd88dba6a9883369)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd88dba6a9883369)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd88dba6a9883369)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd88dba6a9883369)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd88dba6a9883369)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd88dba6a9883369)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd88dba6a9883369)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd88dba6a9883369)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd88dba6a9883369)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd88dba6a9883369)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd88dba6a9883369)]
    fn reference_cd88dba6a9883369(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd88dba6a9883369"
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
                criterion::BenchmarkId::new(NATIVE_6D60E8C1C43158E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6d60e8c1c43158e1(regime);
                    bencher.iter(|| native_6d60e8c1c43158e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6D60E8C1C43158E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6d60e8c1c43158e1(regime);
                    bencher.iter(|| rust_6d60e8c1c43158e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6D60E8C1C43158E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6d60e8c1c43158e1(regime);
                    bencher.iter(|| reference_6d60e8c1c43158e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E41C5EDCF124BC88.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e41c5edcf124bc88(regime);
                    bencher.iter(|| rust_e41c5edcf124bc88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E41C5EDCF124BC88.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e41c5edcf124bc88(regime);
                    bencher.iter(|| reference_e41c5edcf124bc88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0217161F418422CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0217161f418422cc(regime);
                    bencher.iter(|| rust_0217161f418422cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0217161F418422CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0217161f418422cc(regime);
                    bencher.iter(|| reference_0217161f418422cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF5E1BBCE3E48791.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf5e1bbce3e48791(regime);
                    bencher.iter(|| native_cf5e1bbce3e48791(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF5E1BBCE3E48791.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf5e1bbce3e48791(regime);
                    bencher.iter(|| rust_cf5e1bbce3e48791(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF5E1BBCE3E48791.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf5e1bbce3e48791(regime);
                    bencher.iter(|| reference_cf5e1bbce3e48791(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3A823E2C51431C13.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3a823e2c51431c13(regime);
                    bencher.iter(|| native_3a823e2c51431c13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A823E2C51431C13.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a823e2c51431c13(regime);
                    bencher.iter(|| rust_3a823e2c51431c13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A823E2C51431C13.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a823e2c51431c13(regime);
                    bencher.iter(|| reference_3a823e2c51431c13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8245BFBB290EA12B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8245bfbb290ea12b(regime);
                    bencher.iter(|| native_8245bfbb290ea12b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8245BFBB290EA12B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8245bfbb290ea12b(regime);
                    bencher.iter(|| rust_8245bfbb290ea12b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8245BFBB290EA12B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8245bfbb290ea12b(regime);
                    bencher.iter(|| reference_8245bfbb290ea12b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_445E655B70892303.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_445e655b70892303(regime);
                    bencher.iter(|| native_445e655b70892303(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_445E655B70892303.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_445e655b70892303(regime);
                    bencher.iter(|| rust_445e655b70892303(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_445E655B70892303.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_445e655b70892303(regime);
                    bencher.iter(|| reference_445e655b70892303(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AA306DC9BD22A614.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aa306dc9bd22a614(regime);
                    bencher.iter(|| native_aa306dc9bd22a614(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AA306DC9BD22A614.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aa306dc9bd22a614(regime);
                    bencher.iter(|| rust_aa306dc9bd22a614(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA306DC9BD22A614.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa306dc9bd22a614(regime);
                    bencher.iter(|| reference_aa306dc9bd22a614(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5E9F23F2FDA971F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e9f23f2fda971f7(regime);
                    bencher.iter(|| native_5e9f23f2fda971f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E9F23F2FDA971F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e9f23f2fda971f7(regime);
                    bencher.iter(|| rust_5e9f23f2fda971f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E9F23F2FDA971F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e9f23f2fda971f7(regime);
                    bencher.iter(|| reference_5e9f23f2fda971f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0536CE4804F92E3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0536ce4804f92e3b(regime);
                    bencher.iter(|| native_0536ce4804f92e3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0536CE4804F92E3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0536ce4804f92e3b(regime);
                    bencher.iter(|| rust_0536ce4804f92e3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0536CE4804F92E3B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0536ce4804f92e3b(regime);
                    bencher.iter(|| reference_0536ce4804f92e3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17349D517A85C5EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17349d517a85c5ea(regime);
                    bencher.iter(|| rust_17349d517a85c5ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17349D517A85C5EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17349d517a85c5ea(regime);
                    bencher.iter(|| reference_17349d517a85c5ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35BAB939524B10DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35bab939524b10df(regime);
                    bencher.iter(|| rust_35bab939524b10df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35BAB939524B10DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35bab939524b10df(regime);
                    bencher.iter(|| reference_35bab939524b10df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D53EB0D51E0758C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d53eb0d51e0758c5(regime);
                    bencher.iter(|| rust_d53eb0d51e0758c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D53EB0D51E0758C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d53eb0d51e0758c5(regime);
                    bencher.iter(|| reference_d53eb0d51e0758c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ABC357D37F5F8E33.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_abc357d37f5f8e33(regime);
                    bencher.iter(|| rust_abc357d37f5f8e33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ABC357D37F5F8E33.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_abc357d37f5f8e33(regime);
                    bencher.iter(|| reference_abc357d37f5f8e33(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B6A60A099AB3904F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b6a60a099ab3904f(regime);
                    bencher.iter(|| rust_b6a60a099ab3904f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6A60A099AB3904F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6a60a099ab3904f(regime);
                    bencher.iter(|| reference_b6a60a099ab3904f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3CC668FFE6367261.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3cc668ffe6367261(regime);
                    bencher.iter(|| native_3cc668ffe6367261(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3CC668FFE6367261.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3cc668ffe6367261(regime);
                    bencher.iter(|| rust_3cc668ffe6367261(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3CC668FFE6367261.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3cc668ffe6367261(regime);
                    bencher.iter(|| reference_3cc668ffe6367261(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5A4A095E61BEEA5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5a4a095e61beea5f(regime);
                    bencher.iter(|| native_5a4a095e61beea5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A4A095E61BEEA5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a4a095e61beea5f(regime);
                    bencher.iter(|| rust_5a4a095e61beea5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A4A095E61BEEA5F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a4a095e61beea5f(regime);
                    bencher.iter(|| reference_5a4a095e61beea5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E272A1080375E1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e272a1080375e1c(regime);
                    bencher.iter(|| rust_5e272a1080375e1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E272A1080375E1C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e272a1080375e1c(regime);
                    bencher.iter(|| reference_5e272a1080375e1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4F62413F06891384.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4f62413f06891384(regime);
                    bencher.iter(|| rust_4f62413f06891384(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4F62413F06891384.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4f62413f06891384(regime);
                    bencher.iter(|| reference_4f62413f06891384(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_31223BE8B3F1E0A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_31223be8b3f1e0a0(regime);
                    bencher.iter(|| rust_31223be8b3f1e0a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31223BE8B3F1E0A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31223be8b3f1e0a0(regime);
                    bencher.iter(|| reference_31223be8b3f1e0a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_57205D412DEE14C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_57205d412dee14c6(regime);
                    bencher.iter(|| rust_57205d412dee14c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57205D412DEE14C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57205d412dee14c6(regime);
                    bencher.iter(|| reference_57205d412dee14c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF10FFF08CB92334.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af10fff08cb92334(regime);
                    bencher.iter(|| rust_af10fff08cb92334(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF10FFF08CB92334.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af10fff08cb92334(regime);
                    bencher.iter(|| reference_af10fff08cb92334(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0EAA53E53D1536C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0eaa53e53d1536c2(regime);
                    bencher.iter(|| rust_0eaa53e53d1536c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0EAA53E53D1536C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0eaa53e53d1536c2(regime);
                    bencher.iter(|| reference_0eaa53e53d1536c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF93E9ECA8A3C444.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf93e9eca8a3c444(regime);
                    bencher.iter(|| rust_cf93e9eca8a3c444(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF93E9ECA8A3C444.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf93e9eca8a3c444(regime);
                    bencher.iter(|| reference_cf93e9eca8a3c444(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_341294CAA6C8C056.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_341294caa6c8c056(regime);
                    bencher.iter(|| rust_341294caa6c8c056(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_341294CAA6C8C056.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_341294caa6c8c056(regime);
                    bencher.iter(|| reference_341294caa6c8c056(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AC8E7DC3CA3808BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac8e7dc3ca3808be(regime);
                    bencher.iter(|| rust_ac8e7dc3ca3808be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC8E7DC3CA3808BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac8e7dc3ca3808be(regime);
                    bencher.iter(|| reference_ac8e7dc3ca3808be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB5522509D7A43C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb5522509d7a43c6(regime);
                    bencher.iter(|| rust_fb5522509d7a43c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB5522509D7A43C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb5522509d7a43c6(regime);
                    bencher.iter(|| reference_fb5522509d7a43c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D76AD069394BF1E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d76ad069394bf1e8(regime);
                    bencher.iter(|| rust_d76ad069394bf1e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D76AD069394BF1E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d76ad069394bf1e8(regime);
                    bencher.iter(|| reference_d76ad069394bf1e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D3F026ECBEDAA1B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d3f026ecbedaa1b0(regime);
                    bencher.iter(|| rust_d3f026ecbedaa1b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D3F026ECBEDAA1B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d3f026ecbedaa1b0(regime);
                    bencher.iter(|| reference_d3f026ecbedaa1b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1FCD8621B4285C92.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1fcd8621b4285c92(regime);
                    bencher.iter(|| rust_1fcd8621b4285c92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1FCD8621B4285C92.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1fcd8621b4285c92(regime);
                    bencher.iter(|| reference_1fcd8621b4285c92(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B552956D794D98F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b552956d794d98f(regime);
                    bencher.iter(|| rust_7b552956d794d98f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B552956D794D98F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b552956d794d98f(regime);
                    bencher.iter(|| reference_7b552956d794d98f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD88DBA6A9883369.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd88dba6a9883369(regime);
                    bencher.iter(|| rust_cd88dba6a9883369(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD88DBA6A9883369.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd88dba6a9883369(regime);
                    bencher.iter(|| reference_cd88dba6a9883369(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_6D60E8C1C43158E1 , RUST_6D60E8C1C43158E1 , REFERENCE_6D60E8C1C43158E1 , RUST_E41C5EDCF124BC88 , REFERENCE_E41C5EDCF124BC88 , RUST_0217161F418422CC , REFERENCE_0217161F418422CC , NATIVE_CF5E1BBCE3E48791 , RUST_CF5E1BBCE3E48791 , REFERENCE_CF5E1BBCE3E48791 , NATIVE_3A823E2C51431C13 , RUST_3A823E2C51431C13 , REFERENCE_3A823E2C51431C13 , NATIVE_8245BFBB290EA12B , RUST_8245BFBB290EA12B , REFERENCE_8245BFBB290EA12B , NATIVE_445E655B70892303 , RUST_445E655B70892303 , REFERENCE_445E655B70892303 , NATIVE_AA306DC9BD22A614 , RUST_AA306DC9BD22A614 , REFERENCE_AA306DC9BD22A614 , NATIVE_5E9F23F2FDA971F7 , RUST_5E9F23F2FDA971F7 , REFERENCE_5E9F23F2FDA971F7 , NATIVE_0536CE4804F92E3B , RUST_0536CE4804F92E3B , REFERENCE_0536CE4804F92E3B , RUST_17349D517A85C5EA , REFERENCE_17349D517A85C5EA , RUST_35BAB939524B10DF , REFERENCE_35BAB939524B10DF , RUST_D53EB0D51E0758C5 , REFERENCE_D53EB0D51E0758C5 , RUST_ABC357D37F5F8E33 , REFERENCE_ABC357D37F5F8E33 , RUST_B6A60A099AB3904F , REFERENCE_B6A60A099AB3904F , NATIVE_3CC668FFE6367261 , RUST_3CC668FFE6367261 , REFERENCE_3CC668FFE6367261 , NATIVE_5A4A095E61BEEA5F , RUST_5A4A095E61BEEA5F , REFERENCE_5A4A095E61BEEA5F , RUST_5E272A1080375E1C , REFERENCE_5E272A1080375E1C , RUST_4F62413F06891384 , REFERENCE_4F62413F06891384 , RUST_31223BE8B3F1E0A0 , REFERENCE_31223BE8B3F1E0A0 , RUST_57205D412DEE14C6 , REFERENCE_57205D412DEE14C6 , RUST_AF10FFF08CB92334 , REFERENCE_AF10FFF08CB92334 , RUST_0EAA53E53D1536C2 , REFERENCE_0EAA53E53D1536C2 , RUST_CF93E9ECA8A3C444 , REFERENCE_CF93E9ECA8A3C444 , RUST_341294CAA6C8C056 , REFERENCE_341294CAA6C8C056 , RUST_AC8E7DC3CA3808BE , REFERENCE_AC8E7DC3CA3808BE , RUST_FB5522509D7A43C6 , REFERENCE_FB5522509D7A43C6 , RUST_D76AD069394BF1E8 , REFERENCE_D76AD069394BF1E8 , RUST_D3F026ECBEDAA1B0 , REFERENCE_D3F026ECBEDAA1B0 , RUST_1FCD8621B4285C92 , REFERENCE_1FCD8621B4285C92 , RUST_7B552956D794D98F , REFERENCE_7B552956D794D98F , RUST_CD88DBA6A9883369 , REFERENCE_CD88DBA6A9883369] , } , } ,);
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
