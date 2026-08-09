//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_024";
regexity::regex!(
    Native0,
    "^https://github.com/([\\w-]+)/([\\w-]+)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^https://github.com/([\\w-]+)/([\\w-]+)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^Training\\sset:\\s+\"(.*)\"", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^Training\\sset:\\s+\"(.*)\"", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^https://github.com.*\\.git$", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^https://github.com.*\\.git$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "\\Ahttps://api.github.com/repos/.*\\z",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "\\Ahttps://api.github.com/repos/.*\\z",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^E-value\\sat\\scutoff\\s\\S+\\sfor\\s\\S+\\sdouble\\sstrand\\sdata:\\s+(\\S+)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^E-value\\sat\\scutoff\\s\\S+\\sfor\\s\\S+\\sdouble\\sstrand\\sdata:\\s+(\\S+)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\<quote author=\"(.*?)\"\\>", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\<quote author=\"(.*?)\"\\>", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\<raw\\>(.*?)\\</raw\\>", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\<raw\\>(.*?)\\</raw\\>", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "\\<string\\>[\\/|\\w]{0,20}\\+[\\/|\\+|=|\\w]{59,80}\\<\\/string\\>",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "\\<string\\>[\\/|\\w]{0,20}\\+[\\/|\\+|=|\\w]{59,80}\\<\\/string\\>",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\<body.*?\\>(.*)\\<\\/body\\>", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\<body.*?\\>(.*)\\<\\/body\\>", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\b([A-Z]\\w*)\\b", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\b([A-Z]\\w*)\\b", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\b([a-zA-Z]\\w*)\\b", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\b([a-zA-Z]\\w*)\\b", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "\\b([\\w-]+\\@(lists\\.)?bestpractical.com)\\b",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "\\b([\\w-]+\\@(lists\\.)?bestpractical.com)\\b",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\b(\\d+)(:)(\\d+)\\b", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\b(\\d+)(:)(\\d+)\\b", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\b(Sprint)[: ]([^;,/ ]+)", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\b(Sprint)[: ]([^;,/ ]+)", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\b(?:(local)\\s+\\b)", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\b(?:(local)\\s+\\b)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "\\b(T-Mobile)[_ ]?(.{0,200}?)Build",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\b(T-Mobile)[_ ]?(.{0,200}?)Build", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\b(T-Mobile)_([^_]+)_(.{0,200}) Build",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\\b(T-Mobile)_([^_]+)_(.{0,200}) Build",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\b[a-zA-Z_]\\w*\\b", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\b[a-zA-Z_]\\w*\\b", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\b\\d{1,2}\\.? [^\\d ]+\\b", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\b\\d{1,2}\\.? [^\\d ]+\\b", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\b-?[0-9]+(\\.[0-9])?\\s*%", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\b-?[0-9]+(\\.[0-9])?\\s*%", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\b_([1-9]\\d*)", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\b_([1-9]\\d*)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\beval:(\\w+)", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\beval:(\\w+)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\brelay=([^,]+)", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\brelay=([^,]+)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\bto=<([^>]*)>", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\bto=<([^>]*)>", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\bJOIN\\s+(\\w+)", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\bJOIN\\s+(\\w+)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\bFROM\\s+(\\w+)", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\bFROM\\s+(\\w+)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\bscantime=\\d+", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\bscantime=\\d+", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "\\bclass\\s+\\w+Test\\s+extends\\b",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\bclass\\s+\\w+Test\\s+extends\\b", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\bFirePHP/\\d+\\.\\d+\\b", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\bFirePHP/\\d+\\.\\d+\\b", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\bName\\s+Id\\s+Version\\b", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\bName\\s+Id\\s+Version\\b", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "\\bExecuteGlobal\\s{1,20}request\\(",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "\\bExecuteGlobal\\s{1,20}request\\(",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\\bexecute[\\s\\(]{1,20}request\\(",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\bexecute[\\s\\(]{1,20}request\\(", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12604usize,
        id: "7dccdd2cde68ef18",
        pattern: "^https://github.com/([\\w-]+)/([\\w-]+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/formula_auditor.rb",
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
        index: 10867usize,
        id: "ca60ede64e7dfcbb",
        pattern: "^Training\\sset:\\s+\"(.*)\"",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SearchIO/erpin.pm",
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
        index: 12603usize,
        id: "42460cdc61bc523c",
        pattern: "^https://github.com.*\\.git$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/homepage_helper.rb",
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
        index: 7225usize,
        id: "465006efe6816470",
        pattern: "\\Ahttps://api.github.com/repos/.*\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/models/github_issue.rb",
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
        index: 10708usize,
        id: "27b26cbbc54ab121",
        pattern: "^E-value\\sat\\scutoff\\s\\S+\\sfor\\s\\S+\\sdouble\\sstrand\\sdata:\\s+(\\S+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SearchIO/erpin.pm",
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
        index: 6925usize,
        id: "20eb04b3343f5489",
        pattern: "\\<quote author=\"(.*?)\"\\>",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/script/import_scripts/nabble.rb",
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
        index: 6926usize,
        id: "083c65f1c1d6c70e",
        pattern: "\\<raw\\>(.*?)\\</raw\\>",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/script/import_scripts/nabble.rb",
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
        index: 6927usize,
        id: "8c0539cd68c1176f",
        pattern: "\\<string\\>[\\/|\\w]{0,20}\\+[\\/|\\+|=|\\w]{59,80}\\<\\/string\\>",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_malware_MacOS_plist_suspicious.yar",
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
        index: 6921usize,
        id: "7f4928637ffcd390",
        pattern: "\\<body.*?\\>(.*)\\<\\/body\\>",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Email.php",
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
        index: 7651usize,
        id: "4030c0d66a98f34b",
        pattern: "\\b([A-Z]\\w*)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/georgewfraser/java-language-server/blob/58daaa29a0e2fe22764283607da6801cf8b493b9/lib/java.tmLanguage.json",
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
        index: 7656usize,
        id: "773ca728ff53e66b",
        pattern: "\\b([a-zA-Z]\\w*)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/NightrainsRbx/RobloxLsp/blob/772b521ab63256bf93bbaa22218d985d8191649d/syntaxes/lua.tmLanguage.json",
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
        index: 7654usize,
        id: "c7ff41dcb4b7de46",
        pattern: "\\b([\\w-]+\\@(lists\\.)?bestpractical.com)\\b",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/devel/tools/rt-static-docs",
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
        index: 7660usize,
        id: "fb080c8a66f49248",
        pattern: "\\b(\\d+)(:)(\\d+)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/Digital-EDA/Digital-IDE/blob/a2ac69c5c589929ca92d5b50a6f3c44535a394bb/syntaxes/vvp.tmLanguage.json",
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
        index: 7640usize,
        id: "dde112d81762c4ae",
        pattern: "\\b(Sprint)[: ]([^;,/ ]+)",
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
        index: 7587usize,
        id: "a0e71ea32cfaf0e5",
        pattern: "\\b(?:(local)\\s+\\b)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/NightrainsRbx/RobloxLsp/blob/772b521ab63256bf93bbaa22218d985d8191649d/syntaxes/lua.tmLanguage.json",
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
        index: 7642usize,
        id: "5f6372730bfc37d5",
        pattern: "\\b(T-Mobile)[_ ]?(.{0,200}?)Build",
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
        index: 7643usize,
        id: "af09420b49fa5167",
        pattern: "\\b(T-Mobile)_([^_]+)_(.{0,200}) Build",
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
        index: 7837usize,
        id: "852022461f89d427",
        pattern: "\\b[a-zA-Z_]\\w*\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/NightrainsRbx/RobloxLsp/blob/772b521ab63256bf93bbaa22218d985d8191649d/syntaxes/lua.tmLanguage.json",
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
        index: 7852usize,
        id: "ddf215904e63159e",
        pattern: "\\b\\d{1,2}\\.? [^\\d ]+\\b",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/functions.php",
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
        index: 7754usize,
        id: "1b7016d6401bec4c",
        pattern: "\\b-?[0-9]+(\\.[0-9])?\\s*%",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/fastly/vscode-fastly-vcl/blob/01f09f5392d82d3544fe33e086d5fd718083d4c6/syntaxes/vcl.tmLanguage.json",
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
        index: 7859usize,
        id: "1bb36bb4dd6aad08",
        pattern: "\\b_([1-9]\\d*)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/Locale/Maketext/Simple.pm",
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
        index: 7894usize,
        id: "18eaac4936a00332",
        pattern: "\\beval:(\\w+)",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/build/parse-rules-for-masses",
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
        index: 7967usize,
        id: "8f57f9df7eab419f",
        pattern: "\\brelay=([^,]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/MailLogTool.php",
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
        index: 7995usize,
        id: "17c20303c00d703a",
        pattern: "\\bto=<([^>]*)>",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/MailLogTool.php",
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
        index: 7783usize,
        id: "370b7328eb521080",
        pattern: "\\bJOIN\\s+(\\w+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/services/user_query_validator.rb",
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
        index: 7777usize,
        id: "a367810e2d0d8214",
        pattern: "\\bFROM\\s+(\\w+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/services/user_query_validator.rb",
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
        index: 7970usize,
        id: "fd4c565d031087e3",
        pattern: "\\bscantime=\\d+",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/masses/logdiff",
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
        index: 7885usize,
        id: "a5b0789dd0d5fe34",
        pattern: "\\bclass\\s+\\w+Test\\s+extends\\b",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/DevOps/StaticAnalyze/Danger/Rules/MissingPackageAttributeInTests.php",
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
        index: 7778usize,
        id: "82d15d575748f440",
        pattern: "\\bFirePHP/\\d+\\.\\d+\\b",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Bridge/Monolog/Handler/FirePHPHandler.php",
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
        index: 7790usize,
        id: "c9ddbf6a20584577",
        pattern: "\\bName\\s+Id\\s+Version\\b",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/bundle/extensions/winget.rb",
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
        index: 7776usize,
        id: "1ec7709df8cd6476",
        pattern: "\\bExecuteGlobal\\s{1,20}request\\(",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7904usize,
        id: "4393f29bce9bda7d",
        pattern: "\\bexecute[\\s\\(]{1,20}request\\(",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
    fn setup_native_7dccdd2cde68ef18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7DCCDD2CDE68EF18,
        GROUP_NAME,
        "count_pcre_https_github_com_w_7dccdd2cde68ef18"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7dccdd2cde68ef18)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7dccdd2cde68ef18)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7dccdd2cde68ef18)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7dccdd2cde68ef18)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7dccdd2cde68ef18)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7dccdd2cde68ef18)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7dccdd2cde68ef18)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7dccdd2cde68ef18)]
    #[bench::space_run(args = (8usize), setup = setup_native_7dccdd2cde68ef18)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7dccdd2cde68ef18)]
    #[bench::alternating(args = (10usize), setup = setup_native_7dccdd2cde68ef18)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7dccdd2cde68ef18)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7dccdd2cde68ef18)]
    fn native_7dccdd2cde68ef18(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7dccdd2cde68ef18"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7dccdd2cde68ef18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7DCCDD2CDE68EF18,
        GROUP_NAME,
        "count_rust_https_github_com_w_7dccdd2cde68ef18"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7dccdd2cde68ef18)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7dccdd2cde68ef18)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7dccdd2cde68ef18)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7dccdd2cde68ef18)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7dccdd2cde68ef18)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7dccdd2cde68ef18)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7dccdd2cde68ef18)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7dccdd2cde68ef18)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7dccdd2cde68ef18)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7dccdd2cde68ef18)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7dccdd2cde68ef18)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7dccdd2cde68ef18)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7dccdd2cde68ef18)]
    fn rust_7dccdd2cde68ef18(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7dccdd2cde68ef18"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7dccdd2cde68ef18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7DCCDD2CDE68EF18,
        GROUP_NAME,
        "count_rust_https_github_com_w_7dccdd2cde68ef18"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7dccdd2cde68ef18)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7dccdd2cde68ef18)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7dccdd2cde68ef18)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7dccdd2cde68ef18)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7dccdd2cde68ef18)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7dccdd2cde68ef18)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7dccdd2cde68ef18)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7dccdd2cde68ef18)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7dccdd2cde68ef18)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7dccdd2cde68ef18)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7dccdd2cde68ef18)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7dccdd2cde68ef18)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7dccdd2cde68ef18)]
    fn reference_7dccdd2cde68ef18(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7dccdd2cde68ef18"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ca60ede64e7dfcbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CA60EDE64E7DFCBB,
        GROUP_NAME,
        "count_pcre_training_sset_s_ca60ede64e7dfcbb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ca60ede64e7dfcbb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ca60ede64e7dfcbb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ca60ede64e7dfcbb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ca60ede64e7dfcbb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ca60ede64e7dfcbb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ca60ede64e7dfcbb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ca60ede64e7dfcbb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ca60ede64e7dfcbb)]
    #[bench::space_run(args = (8usize), setup = setup_native_ca60ede64e7dfcbb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ca60ede64e7dfcbb)]
    #[bench::alternating(args = (10usize), setup = setup_native_ca60ede64e7dfcbb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ca60ede64e7dfcbb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ca60ede64e7dfcbb)]
    fn native_ca60ede64e7dfcbb(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ca60ede64e7dfcbb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca60ede64e7dfcbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA60EDE64E7DFCBB,
        GROUP_NAME,
        "count_rust_training_sset_s_ca60ede64e7dfcbb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca60ede64e7dfcbb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca60ede64e7dfcbb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca60ede64e7dfcbb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca60ede64e7dfcbb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca60ede64e7dfcbb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca60ede64e7dfcbb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca60ede64e7dfcbb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca60ede64e7dfcbb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca60ede64e7dfcbb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca60ede64e7dfcbb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca60ede64e7dfcbb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca60ede64e7dfcbb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca60ede64e7dfcbb)]
    fn rust_ca60ede64e7dfcbb(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca60ede64e7dfcbb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca60ede64e7dfcbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA60EDE64E7DFCBB,
        GROUP_NAME,
        "count_rust_training_sset_s_ca60ede64e7dfcbb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca60ede64e7dfcbb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca60ede64e7dfcbb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca60ede64e7dfcbb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca60ede64e7dfcbb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca60ede64e7dfcbb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca60ede64e7dfcbb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca60ede64e7dfcbb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca60ede64e7dfcbb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca60ede64e7dfcbb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca60ede64e7dfcbb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca60ede64e7dfcbb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca60ede64e7dfcbb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca60ede64e7dfcbb)]
    fn reference_ca60ede64e7dfcbb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca60ede64e7dfcbb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_42460cdc61bc523c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_42460CDC61BC523C,
        GROUP_NAME,
        "count_pcre_https_github_com_git_42460cdc61bc523c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_42460cdc61bc523c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_42460cdc61bc523c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_42460cdc61bc523c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_42460cdc61bc523c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_42460cdc61bc523c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_42460cdc61bc523c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_42460cdc61bc523c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_42460cdc61bc523c)]
    #[bench::space_run(args = (8usize), setup = setup_native_42460cdc61bc523c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_42460cdc61bc523c)]
    #[bench::alternating(args = (10usize), setup = setup_native_42460cdc61bc523c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_42460cdc61bc523c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_42460cdc61bc523c)]
    fn native_42460cdc61bc523c(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_42460cdc61bc523c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_42460cdc61bc523c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_42460CDC61BC523C,
        GROUP_NAME,
        "count_rust_https_github_com_git_42460cdc61bc523c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_42460cdc61bc523c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_42460cdc61bc523c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_42460cdc61bc523c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_42460cdc61bc523c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_42460cdc61bc523c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_42460cdc61bc523c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_42460cdc61bc523c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_42460cdc61bc523c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_42460cdc61bc523c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_42460cdc61bc523c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_42460cdc61bc523c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_42460cdc61bc523c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_42460cdc61bc523c)]
    fn rust_42460cdc61bc523c(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_42460cdc61bc523c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_42460cdc61bc523c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_42460CDC61BC523C,
        GROUP_NAME,
        "count_rust_https_github_com_git_42460cdc61bc523c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_42460cdc61bc523c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_42460cdc61bc523c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_42460cdc61bc523c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_42460cdc61bc523c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_42460cdc61bc523c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_42460cdc61bc523c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_42460cdc61bc523c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_42460cdc61bc523c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_42460cdc61bc523c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_42460cdc61bc523c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_42460cdc61bc523c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_42460cdc61bc523c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_42460cdc61bc523c)]
    fn reference_42460cdc61bc523c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_42460cdc61bc523c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_465006efe6816470(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_465006EFE6816470,
        GROUP_NAME,
        "count_rust_ahttps_api_github_com_465006efe6816470"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_465006efe6816470)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_465006efe6816470)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_465006efe6816470)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_465006efe6816470)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_465006efe6816470)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_465006efe6816470)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_465006efe6816470)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_465006efe6816470)]
    #[bench::space_run(args = (8usize), setup = setup_rust_465006efe6816470)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_465006efe6816470)]
    #[bench::alternating(args = (10usize), setup = setup_rust_465006efe6816470)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_465006efe6816470)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_465006efe6816470)]
    fn rust_465006efe6816470(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_465006efe6816470"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_465006efe6816470(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_465006EFE6816470,
        GROUP_NAME,
        "count_rust_ahttps_api_github_com_465006efe6816470"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_465006efe6816470)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_465006efe6816470)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_465006efe6816470)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_465006efe6816470)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_465006efe6816470)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_465006efe6816470)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_465006efe6816470)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_465006efe6816470)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_465006efe6816470)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_465006efe6816470)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_465006efe6816470)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_465006efe6816470)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_465006efe6816470)]
    fn reference_465006efe6816470(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_465006efe6816470"
        );
        std::hint::black_box(result)
    }
    fn setup_native_27b26cbbc54ab121(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_27B26CBBC54AB121,
        GROUP_NAME,
        "count_pcre_e_value_sat_scutoff_27b26cbbc54ab121"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_27b26cbbc54ab121)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_27b26cbbc54ab121)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_27b26cbbc54ab121)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_27b26cbbc54ab121)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_27b26cbbc54ab121)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_27b26cbbc54ab121)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_27b26cbbc54ab121)]
    #[bench::zero_run(args = (7usize), setup = setup_native_27b26cbbc54ab121)]
    #[bench::space_run(args = (8usize), setup = setup_native_27b26cbbc54ab121)]
    #[bench::newline_run(args = (9usize), setup = setup_native_27b26cbbc54ab121)]
    #[bench::alternating(args = (10usize), setup = setup_native_27b26cbbc54ab121)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_27b26cbbc54ab121)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_27b26cbbc54ab121)]
    fn native_27b26cbbc54ab121(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_27b26cbbc54ab121"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_27b26cbbc54ab121(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_27B26CBBC54AB121,
        GROUP_NAME,
        "count_rust_e_value_sat_scutoff_27b26cbbc54ab121"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_27b26cbbc54ab121)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_27b26cbbc54ab121)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_27b26cbbc54ab121)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_27b26cbbc54ab121)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_27b26cbbc54ab121)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_27b26cbbc54ab121)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_27b26cbbc54ab121)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_27b26cbbc54ab121)]
    #[bench::space_run(args = (8usize), setup = setup_rust_27b26cbbc54ab121)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_27b26cbbc54ab121)]
    #[bench::alternating(args = (10usize), setup = setup_rust_27b26cbbc54ab121)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_27b26cbbc54ab121)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_27b26cbbc54ab121)]
    fn rust_27b26cbbc54ab121(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_27b26cbbc54ab121"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_27b26cbbc54ab121(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_27B26CBBC54AB121,
        GROUP_NAME,
        "count_rust_e_value_sat_scutoff_27b26cbbc54ab121"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_27b26cbbc54ab121)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_27b26cbbc54ab121)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_27b26cbbc54ab121)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_27b26cbbc54ab121)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_27b26cbbc54ab121)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_27b26cbbc54ab121)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_27b26cbbc54ab121)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_27b26cbbc54ab121)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_27b26cbbc54ab121)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_27b26cbbc54ab121)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_27b26cbbc54ab121)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_27b26cbbc54ab121)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_27b26cbbc54ab121)]
    fn reference_27b26cbbc54ab121(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_27b26cbbc54ab121"
        );
        std::hint::black_box(result)
    }
    fn setup_native_20eb04b3343f5489(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_20EB04B3343F5489,
        GROUP_NAME,
        "count_pcre_quote_author_20eb04b3343f5489"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_20eb04b3343f5489)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_20eb04b3343f5489)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_20eb04b3343f5489)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_20eb04b3343f5489)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_20eb04b3343f5489)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_20eb04b3343f5489)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_20eb04b3343f5489)]
    #[bench::zero_run(args = (7usize), setup = setup_native_20eb04b3343f5489)]
    #[bench::space_run(args = (8usize), setup = setup_native_20eb04b3343f5489)]
    #[bench::newline_run(args = (9usize), setup = setup_native_20eb04b3343f5489)]
    #[bench::alternating(args = (10usize), setup = setup_native_20eb04b3343f5489)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_20eb04b3343f5489)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_20eb04b3343f5489)]
    fn native_20eb04b3343f5489(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_20eb04b3343f5489"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20eb04b3343f5489(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_20EB04B3343F5489,
        GROUP_NAME,
        "count_rust_quote_author_20eb04b3343f5489"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_20eb04b3343f5489)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20eb04b3343f5489)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20eb04b3343f5489)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20eb04b3343f5489)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20eb04b3343f5489)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20eb04b3343f5489)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20eb04b3343f5489)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20eb04b3343f5489)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20eb04b3343f5489)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20eb04b3343f5489)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20eb04b3343f5489)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20eb04b3343f5489)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20eb04b3343f5489)]
    fn rust_20eb04b3343f5489(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20eb04b3343f5489"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20eb04b3343f5489(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20EB04B3343F5489,
        GROUP_NAME,
        "count_rust_quote_author_20eb04b3343f5489"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20eb04b3343f5489)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20eb04b3343f5489)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20eb04b3343f5489)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20eb04b3343f5489)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20eb04b3343f5489)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20eb04b3343f5489)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20eb04b3343f5489)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20eb04b3343f5489)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20eb04b3343f5489)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20eb04b3343f5489)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20eb04b3343f5489)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20eb04b3343f5489)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20eb04b3343f5489)]
    fn reference_20eb04b3343f5489(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20eb04b3343f5489"
        );
        std::hint::black_box(result)
    }
    fn setup_native_083c65f1c1d6c70e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_083C65F1C1D6C70E,
        GROUP_NAME,
        "count_pcre_raw_raw_083c65f1c1d6c70e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_083c65f1c1d6c70e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_083c65f1c1d6c70e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_083c65f1c1d6c70e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_083c65f1c1d6c70e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_083c65f1c1d6c70e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_083c65f1c1d6c70e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_083c65f1c1d6c70e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_083c65f1c1d6c70e)]
    #[bench::space_run(args = (8usize), setup = setup_native_083c65f1c1d6c70e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_083c65f1c1d6c70e)]
    #[bench::alternating(args = (10usize), setup = setup_native_083c65f1c1d6c70e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_083c65f1c1d6c70e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_083c65f1c1d6c70e)]
    fn native_083c65f1c1d6c70e(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_083c65f1c1d6c70e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_083c65f1c1d6c70e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_083C65F1C1D6C70E,
        GROUP_NAME,
        "count_rust_raw_raw_083c65f1c1d6c70e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_083c65f1c1d6c70e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_083c65f1c1d6c70e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_083c65f1c1d6c70e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_083c65f1c1d6c70e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_083c65f1c1d6c70e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_083c65f1c1d6c70e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_083c65f1c1d6c70e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_083c65f1c1d6c70e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_083c65f1c1d6c70e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_083c65f1c1d6c70e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_083c65f1c1d6c70e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_083c65f1c1d6c70e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_083c65f1c1d6c70e)]
    fn rust_083c65f1c1d6c70e(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_083c65f1c1d6c70e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_083c65f1c1d6c70e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_083C65F1C1D6C70E,
        GROUP_NAME,
        "count_rust_raw_raw_083c65f1c1d6c70e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_083c65f1c1d6c70e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_083c65f1c1d6c70e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_083c65f1c1d6c70e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_083c65f1c1d6c70e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_083c65f1c1d6c70e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_083c65f1c1d6c70e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_083c65f1c1d6c70e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_083c65f1c1d6c70e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_083c65f1c1d6c70e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_083c65f1c1d6c70e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_083c65f1c1d6c70e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_083c65f1c1d6c70e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_083c65f1c1d6c70e)]
    fn reference_083c65f1c1d6c70e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_083c65f1c1d6c70e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8c0539cd68c1176f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8C0539CD68C1176F,
        GROUP_NAME,
        "count_pcre_string_w_0_20_8c0539cd68c1176f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8c0539cd68c1176f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8c0539cd68c1176f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8c0539cd68c1176f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8c0539cd68c1176f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8c0539cd68c1176f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8c0539cd68c1176f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8c0539cd68c1176f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8c0539cd68c1176f)]
    #[bench::space_run(args = (8usize), setup = setup_native_8c0539cd68c1176f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8c0539cd68c1176f)]
    #[bench::alternating(args = (10usize), setup = setup_native_8c0539cd68c1176f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8c0539cd68c1176f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8c0539cd68c1176f)]
    fn native_8c0539cd68c1176f(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8c0539cd68c1176f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c0539cd68c1176f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8C0539CD68C1176F,
        GROUP_NAME,
        "count_rust_string_w_0_20_8c0539cd68c1176f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8c0539cd68c1176f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c0539cd68c1176f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c0539cd68c1176f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c0539cd68c1176f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c0539cd68c1176f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c0539cd68c1176f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c0539cd68c1176f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c0539cd68c1176f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c0539cd68c1176f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c0539cd68c1176f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c0539cd68c1176f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c0539cd68c1176f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c0539cd68c1176f)]
    fn rust_8c0539cd68c1176f(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c0539cd68c1176f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c0539cd68c1176f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C0539CD68C1176F,
        GROUP_NAME,
        "count_rust_string_w_0_20_8c0539cd68c1176f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c0539cd68c1176f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c0539cd68c1176f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c0539cd68c1176f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c0539cd68c1176f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c0539cd68c1176f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c0539cd68c1176f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c0539cd68c1176f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c0539cd68c1176f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c0539cd68c1176f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c0539cd68c1176f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c0539cd68c1176f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c0539cd68c1176f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c0539cd68c1176f)]
    fn reference_8c0539cd68c1176f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c0539cd68c1176f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7f4928637ffcd390(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7F4928637FFCD390,
        GROUP_NAME,
        "count_pcre_body_body_7f4928637ffcd390"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7f4928637ffcd390)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7f4928637ffcd390)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7f4928637ffcd390)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7f4928637ffcd390)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7f4928637ffcd390)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7f4928637ffcd390)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7f4928637ffcd390)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7f4928637ffcd390)]
    #[bench::space_run(args = (8usize), setup = setup_native_7f4928637ffcd390)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7f4928637ffcd390)]
    #[bench::alternating(args = (10usize), setup = setup_native_7f4928637ffcd390)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7f4928637ffcd390)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7f4928637ffcd390)]
    fn native_7f4928637ffcd390(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7f4928637ffcd390"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f4928637ffcd390(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7F4928637FFCD390,
        GROUP_NAME,
        "count_rust_body_body_7f4928637ffcd390"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7f4928637ffcd390)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f4928637ffcd390)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f4928637ffcd390)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f4928637ffcd390)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f4928637ffcd390)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f4928637ffcd390)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f4928637ffcd390)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f4928637ffcd390)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f4928637ffcd390)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f4928637ffcd390)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f4928637ffcd390)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f4928637ffcd390)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f4928637ffcd390)]
    fn rust_7f4928637ffcd390(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f4928637ffcd390"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f4928637ffcd390(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F4928637FFCD390,
        GROUP_NAME,
        "count_rust_body_body_7f4928637ffcd390"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f4928637ffcd390)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f4928637ffcd390)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f4928637ffcd390)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f4928637ffcd390)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f4928637ffcd390)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f4928637ffcd390)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f4928637ffcd390)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f4928637ffcd390)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f4928637ffcd390)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f4928637ffcd390)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f4928637ffcd390)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f4928637ffcd390)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f4928637ffcd390)]
    fn reference_7f4928637ffcd390(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f4928637ffcd390"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4030c0d66a98f34b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4030C0D66A98F34B,
        GROUP_NAME,
        "count_pcre_b_a_z_w_4030c0d66a98f34b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4030c0d66a98f34b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4030c0d66a98f34b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4030c0d66a98f34b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4030c0d66a98f34b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4030c0d66a98f34b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4030c0d66a98f34b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4030c0d66a98f34b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4030c0d66a98f34b)]
    #[bench::space_run(args = (8usize), setup = setup_native_4030c0d66a98f34b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4030c0d66a98f34b)]
    #[bench::alternating(args = (10usize), setup = setup_native_4030c0d66a98f34b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4030c0d66a98f34b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4030c0d66a98f34b)]
    fn native_4030c0d66a98f34b(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4030c0d66a98f34b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4030c0d66a98f34b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4030C0D66A98F34B,
        GROUP_NAME,
        "count_rust_b_a_z_w_4030c0d66a98f34b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4030c0d66a98f34b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4030c0d66a98f34b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4030c0d66a98f34b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4030c0d66a98f34b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4030c0d66a98f34b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4030c0d66a98f34b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4030c0d66a98f34b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4030c0d66a98f34b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4030c0d66a98f34b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4030c0d66a98f34b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4030c0d66a98f34b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4030c0d66a98f34b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4030c0d66a98f34b)]
    fn rust_4030c0d66a98f34b(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4030c0d66a98f34b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4030c0d66a98f34b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4030C0D66A98F34B,
        GROUP_NAME,
        "count_rust_b_a_z_w_4030c0d66a98f34b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4030c0d66a98f34b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4030c0d66a98f34b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4030c0d66a98f34b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4030c0d66a98f34b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4030c0d66a98f34b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4030c0d66a98f34b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4030c0d66a98f34b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4030c0d66a98f34b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4030c0d66a98f34b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4030c0d66a98f34b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4030c0d66a98f34b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4030c0d66a98f34b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4030c0d66a98f34b)]
    fn reference_4030c0d66a98f34b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4030c0d66a98f34b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_773ca728ff53e66b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_773CA728FF53E66B,
        GROUP_NAME,
        "count_pcre_b_a_za_z_773ca728ff53e66b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_773ca728ff53e66b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_773ca728ff53e66b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_773ca728ff53e66b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_773ca728ff53e66b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_773ca728ff53e66b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_773ca728ff53e66b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_773ca728ff53e66b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_773ca728ff53e66b)]
    #[bench::space_run(args = (8usize), setup = setup_native_773ca728ff53e66b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_773ca728ff53e66b)]
    #[bench::alternating(args = (10usize), setup = setup_native_773ca728ff53e66b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_773ca728ff53e66b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_773ca728ff53e66b)]
    fn native_773ca728ff53e66b(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_773ca728ff53e66b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_773ca728ff53e66b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_773CA728FF53E66B,
        GROUP_NAME,
        "count_rust_b_a_za_z_773ca728ff53e66b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_773ca728ff53e66b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_773ca728ff53e66b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_773ca728ff53e66b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_773ca728ff53e66b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_773ca728ff53e66b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_773ca728ff53e66b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_773ca728ff53e66b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_773ca728ff53e66b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_773ca728ff53e66b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_773ca728ff53e66b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_773ca728ff53e66b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_773ca728ff53e66b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_773ca728ff53e66b)]
    fn rust_773ca728ff53e66b(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_773ca728ff53e66b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_773ca728ff53e66b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_773CA728FF53E66B,
        GROUP_NAME,
        "count_rust_b_a_za_z_773ca728ff53e66b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_773ca728ff53e66b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_773ca728ff53e66b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_773ca728ff53e66b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_773ca728ff53e66b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_773ca728ff53e66b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_773ca728ff53e66b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_773ca728ff53e66b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_773ca728ff53e66b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_773ca728ff53e66b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_773ca728ff53e66b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_773ca728ff53e66b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_773ca728ff53e66b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_773ca728ff53e66b)]
    fn reference_773ca728ff53e66b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_773ca728ff53e66b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c7ff41dcb4b7de46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C7FF41DCB4B7DE46,
        GROUP_NAME,
        "count_pcre_b_w_lists_bestpractical_c7ff41dcb4b7de46"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c7ff41dcb4b7de46)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c7ff41dcb4b7de46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c7ff41dcb4b7de46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c7ff41dcb4b7de46)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c7ff41dcb4b7de46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c7ff41dcb4b7de46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c7ff41dcb4b7de46)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c7ff41dcb4b7de46)]
    #[bench::space_run(args = (8usize), setup = setup_native_c7ff41dcb4b7de46)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c7ff41dcb4b7de46)]
    #[bench::alternating(args = (10usize), setup = setup_native_c7ff41dcb4b7de46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c7ff41dcb4b7de46)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c7ff41dcb4b7de46)]
    fn native_c7ff41dcb4b7de46(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c7ff41dcb4b7de46"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c7ff41dcb4b7de46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C7FF41DCB4B7DE46,
        GROUP_NAME,
        "count_rust_b_w_lists_bestpractical_c7ff41dcb4b7de46"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c7ff41dcb4b7de46)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c7ff41dcb4b7de46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c7ff41dcb4b7de46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c7ff41dcb4b7de46)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c7ff41dcb4b7de46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c7ff41dcb4b7de46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c7ff41dcb4b7de46)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c7ff41dcb4b7de46)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c7ff41dcb4b7de46)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c7ff41dcb4b7de46)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c7ff41dcb4b7de46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c7ff41dcb4b7de46)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c7ff41dcb4b7de46)]
    fn rust_c7ff41dcb4b7de46(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c7ff41dcb4b7de46"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c7ff41dcb4b7de46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C7FF41DCB4B7DE46,
        GROUP_NAME,
        "count_rust_b_w_lists_bestpractical_c7ff41dcb4b7de46"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c7ff41dcb4b7de46)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c7ff41dcb4b7de46)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c7ff41dcb4b7de46)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c7ff41dcb4b7de46)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c7ff41dcb4b7de46)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c7ff41dcb4b7de46)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c7ff41dcb4b7de46)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c7ff41dcb4b7de46)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c7ff41dcb4b7de46)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c7ff41dcb4b7de46)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c7ff41dcb4b7de46)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c7ff41dcb4b7de46)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c7ff41dcb4b7de46)]
    fn reference_c7ff41dcb4b7de46(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c7ff41dcb4b7de46"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fb080c8a66f49248(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FB080C8A66F49248,
        GROUP_NAME,
        "count_pcre_b_d_d_b_fb080c8a66f49248"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fb080c8a66f49248)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fb080c8a66f49248)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fb080c8a66f49248)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fb080c8a66f49248)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fb080c8a66f49248)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fb080c8a66f49248)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fb080c8a66f49248)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fb080c8a66f49248)]
    #[bench::space_run(args = (8usize), setup = setup_native_fb080c8a66f49248)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fb080c8a66f49248)]
    #[bench::alternating(args = (10usize), setup = setup_native_fb080c8a66f49248)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fb080c8a66f49248)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fb080c8a66f49248)]
    fn native_fb080c8a66f49248(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fb080c8a66f49248"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb080c8a66f49248(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB080C8A66F49248,
        GROUP_NAME,
        "count_rust_b_d_d_b_fb080c8a66f49248"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb080c8a66f49248)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb080c8a66f49248)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb080c8a66f49248)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb080c8a66f49248)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb080c8a66f49248)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb080c8a66f49248)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb080c8a66f49248)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb080c8a66f49248)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb080c8a66f49248)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb080c8a66f49248)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb080c8a66f49248)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb080c8a66f49248)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb080c8a66f49248)]
    fn rust_fb080c8a66f49248(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb080c8a66f49248"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb080c8a66f49248(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB080C8A66F49248,
        GROUP_NAME,
        "count_rust_b_d_d_b_fb080c8a66f49248"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb080c8a66f49248)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb080c8a66f49248)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb080c8a66f49248)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb080c8a66f49248)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb080c8a66f49248)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb080c8a66f49248)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb080c8a66f49248)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb080c8a66f49248)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb080c8a66f49248)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb080c8a66f49248)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb080c8a66f49248)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb080c8a66f49248)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb080c8a66f49248)]
    fn reference_fb080c8a66f49248(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb080c8a66f49248"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dde112d81762c4ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DDE112D81762C4AE,
        GROUP_NAME,
        "count_rust_b_sprint_dde112d81762c4ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dde112d81762c4ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dde112d81762c4ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dde112d81762c4ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dde112d81762c4ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dde112d81762c4ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dde112d81762c4ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dde112d81762c4ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dde112d81762c4ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dde112d81762c4ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dde112d81762c4ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dde112d81762c4ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dde112d81762c4ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dde112d81762c4ae)]
    fn rust_dde112d81762c4ae(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dde112d81762c4ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dde112d81762c4ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DDE112D81762C4AE,
        GROUP_NAME,
        "count_rust_b_sprint_dde112d81762c4ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dde112d81762c4ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dde112d81762c4ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dde112d81762c4ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dde112d81762c4ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dde112d81762c4ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dde112d81762c4ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dde112d81762c4ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dde112d81762c4ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dde112d81762c4ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dde112d81762c4ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dde112d81762c4ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dde112d81762c4ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dde112d81762c4ae)]
    fn reference_dde112d81762c4ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dde112d81762c4ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0e71ea32cfaf0e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0E71EA32CFAF0E5,
        GROUP_NAME,
        "count_rust_b_local_s_b_a0e71ea32cfaf0e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0e71ea32cfaf0e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0e71ea32cfaf0e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0e71ea32cfaf0e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0e71ea32cfaf0e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0e71ea32cfaf0e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0e71ea32cfaf0e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0e71ea32cfaf0e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0e71ea32cfaf0e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0e71ea32cfaf0e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0e71ea32cfaf0e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0e71ea32cfaf0e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0e71ea32cfaf0e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0e71ea32cfaf0e5)]
    fn rust_a0e71ea32cfaf0e5(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0e71ea32cfaf0e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0e71ea32cfaf0e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0E71EA32CFAF0E5,
        GROUP_NAME,
        "count_rust_b_local_s_b_a0e71ea32cfaf0e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0e71ea32cfaf0e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0e71ea32cfaf0e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0e71ea32cfaf0e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0e71ea32cfaf0e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0e71ea32cfaf0e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0e71ea32cfaf0e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0e71ea32cfaf0e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0e71ea32cfaf0e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0e71ea32cfaf0e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0e71ea32cfaf0e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0e71ea32cfaf0e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0e71ea32cfaf0e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0e71ea32cfaf0e5)]
    fn reference_a0e71ea32cfaf0e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0e71ea32cfaf0e5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5f6372730bfc37d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5F6372730BFC37D5,
        GROUP_NAME,
        "count_pcre_b_t_mobile_0_5f6372730bfc37d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5f6372730bfc37d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5f6372730bfc37d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5f6372730bfc37d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5f6372730bfc37d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5f6372730bfc37d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5f6372730bfc37d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5f6372730bfc37d5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5f6372730bfc37d5)]
    #[bench::space_run(args = (8usize), setup = setup_native_5f6372730bfc37d5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5f6372730bfc37d5)]
    #[bench::alternating(args = (10usize), setup = setup_native_5f6372730bfc37d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5f6372730bfc37d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5f6372730bfc37d5)]
    fn native_5f6372730bfc37d5(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5f6372730bfc37d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f6372730bfc37d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F6372730BFC37D5,
        GROUP_NAME,
        "count_rust_b_t_mobile_0_5f6372730bfc37d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f6372730bfc37d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f6372730bfc37d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f6372730bfc37d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f6372730bfc37d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f6372730bfc37d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f6372730bfc37d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f6372730bfc37d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f6372730bfc37d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f6372730bfc37d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f6372730bfc37d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f6372730bfc37d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f6372730bfc37d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f6372730bfc37d5)]
    fn rust_5f6372730bfc37d5(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f6372730bfc37d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f6372730bfc37d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F6372730BFC37D5,
        GROUP_NAME,
        "count_rust_b_t_mobile_0_5f6372730bfc37d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f6372730bfc37d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f6372730bfc37d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f6372730bfc37d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f6372730bfc37d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f6372730bfc37d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f6372730bfc37d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f6372730bfc37d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f6372730bfc37d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f6372730bfc37d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f6372730bfc37d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f6372730bfc37d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f6372730bfc37d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f6372730bfc37d5)]
    fn reference_5f6372730bfc37d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f6372730bfc37d5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af09420b49fa5167(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF09420B49FA5167,
        GROUP_NAME,
        "count_pcre_b_t_mobile_0_af09420b49fa5167"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af09420b49fa5167)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af09420b49fa5167)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af09420b49fa5167)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af09420b49fa5167)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af09420b49fa5167)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af09420b49fa5167)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af09420b49fa5167)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af09420b49fa5167)]
    #[bench::space_run(args = (8usize), setup = setup_native_af09420b49fa5167)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af09420b49fa5167)]
    #[bench::alternating(args = (10usize), setup = setup_native_af09420b49fa5167)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af09420b49fa5167)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af09420b49fa5167)]
    fn native_af09420b49fa5167(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af09420b49fa5167"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af09420b49fa5167(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF09420B49FA5167,
        GROUP_NAME,
        "count_rust_b_t_mobile_0_af09420b49fa5167"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af09420b49fa5167)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af09420b49fa5167)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af09420b49fa5167)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af09420b49fa5167)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af09420b49fa5167)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af09420b49fa5167)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af09420b49fa5167)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af09420b49fa5167)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af09420b49fa5167)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af09420b49fa5167)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af09420b49fa5167)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af09420b49fa5167)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af09420b49fa5167)]
    fn rust_af09420b49fa5167(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af09420b49fa5167"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af09420b49fa5167(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF09420B49FA5167,
        GROUP_NAME,
        "count_rust_b_t_mobile_0_af09420b49fa5167"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af09420b49fa5167)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af09420b49fa5167)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af09420b49fa5167)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af09420b49fa5167)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af09420b49fa5167)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af09420b49fa5167)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af09420b49fa5167)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af09420b49fa5167)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af09420b49fa5167)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af09420b49fa5167)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af09420b49fa5167)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af09420b49fa5167)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af09420b49fa5167)]
    fn reference_af09420b49fa5167(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af09420b49fa5167"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_852022461f89d427(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_852022461F89D427,
        GROUP_NAME,
        "count_rust_b_a_za_z_852022461f89d427"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_852022461f89d427)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_852022461f89d427)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_852022461f89d427)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_852022461f89d427)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_852022461f89d427)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_852022461f89d427)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_852022461f89d427)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_852022461f89d427)]
    #[bench::space_run(args = (8usize), setup = setup_rust_852022461f89d427)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_852022461f89d427)]
    #[bench::alternating(args = (10usize), setup = setup_rust_852022461f89d427)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_852022461f89d427)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_852022461f89d427)]
    fn rust_852022461f89d427(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_852022461f89d427"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_852022461f89d427(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_852022461F89D427,
        GROUP_NAME,
        "count_rust_b_a_za_z_852022461f89d427"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_852022461f89d427)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_852022461f89d427)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_852022461f89d427)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_852022461f89d427)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_852022461f89d427)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_852022461f89d427)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_852022461f89d427)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_852022461f89d427)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_852022461f89d427)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_852022461f89d427)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_852022461f89d427)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_852022461f89d427)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_852022461f89d427)]
    fn reference_852022461f89d427(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_852022461f89d427"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ddf215904e63159e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DDF215904E63159E,
        GROUP_NAME,
        "count_rust_b_d_1_2_ddf215904e63159e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ddf215904e63159e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ddf215904e63159e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ddf215904e63159e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ddf215904e63159e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ddf215904e63159e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ddf215904e63159e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ddf215904e63159e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ddf215904e63159e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ddf215904e63159e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ddf215904e63159e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ddf215904e63159e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ddf215904e63159e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ddf215904e63159e)]
    fn rust_ddf215904e63159e(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ddf215904e63159e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ddf215904e63159e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DDF215904E63159E,
        GROUP_NAME,
        "count_rust_b_d_1_2_ddf215904e63159e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ddf215904e63159e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ddf215904e63159e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ddf215904e63159e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ddf215904e63159e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ddf215904e63159e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ddf215904e63159e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ddf215904e63159e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ddf215904e63159e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ddf215904e63159e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ddf215904e63159e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ddf215904e63159e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ddf215904e63159e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ddf215904e63159e)]
    fn reference_ddf215904e63159e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ddf215904e63159e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b7016d6401bec4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B7016D6401BEC4C,
        GROUP_NAME,
        "count_rust_b_0_9_0_1b7016d6401bec4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b7016d6401bec4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b7016d6401bec4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b7016d6401bec4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b7016d6401bec4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b7016d6401bec4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b7016d6401bec4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b7016d6401bec4c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b7016d6401bec4c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b7016d6401bec4c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b7016d6401bec4c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b7016d6401bec4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b7016d6401bec4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b7016d6401bec4c)]
    fn rust_1b7016d6401bec4c(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b7016d6401bec4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b7016d6401bec4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B7016D6401BEC4C,
        GROUP_NAME,
        "count_rust_b_0_9_0_1b7016d6401bec4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b7016d6401bec4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b7016d6401bec4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b7016d6401bec4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b7016d6401bec4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b7016d6401bec4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b7016d6401bec4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b7016d6401bec4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b7016d6401bec4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b7016d6401bec4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b7016d6401bec4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b7016d6401bec4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b7016d6401bec4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b7016d6401bec4c)]
    fn reference_1b7016d6401bec4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b7016d6401bec4c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1bb36bb4dd6aad08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1BB36BB4DD6AAD08,
        GROUP_NAME,
        "count_rust_b_1_9_d_1bb36bb4dd6aad08"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1bb36bb4dd6aad08)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1bb36bb4dd6aad08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1bb36bb4dd6aad08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1bb36bb4dd6aad08)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1bb36bb4dd6aad08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1bb36bb4dd6aad08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1bb36bb4dd6aad08)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1bb36bb4dd6aad08)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1bb36bb4dd6aad08)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1bb36bb4dd6aad08)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1bb36bb4dd6aad08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1bb36bb4dd6aad08)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1bb36bb4dd6aad08)]
    fn rust_1bb36bb4dd6aad08(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1bb36bb4dd6aad08"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1bb36bb4dd6aad08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1BB36BB4DD6AAD08,
        GROUP_NAME,
        "count_rust_b_1_9_d_1bb36bb4dd6aad08"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1bb36bb4dd6aad08)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1bb36bb4dd6aad08)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1bb36bb4dd6aad08)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1bb36bb4dd6aad08)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1bb36bb4dd6aad08)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1bb36bb4dd6aad08)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1bb36bb4dd6aad08)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1bb36bb4dd6aad08)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1bb36bb4dd6aad08)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1bb36bb4dd6aad08)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1bb36bb4dd6aad08)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1bb36bb4dd6aad08)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1bb36bb4dd6aad08)]
    fn reference_1bb36bb4dd6aad08(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1bb36bb4dd6aad08"
        );
        std::hint::black_box(result)
    }
    fn setup_native_18eaac4936a00332(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_18EAAC4936A00332,
        GROUP_NAME,
        "count_pcre_beval_w_18eaac4936a00332"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_18eaac4936a00332)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_18eaac4936a00332)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_18eaac4936a00332)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_18eaac4936a00332)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_18eaac4936a00332)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_18eaac4936a00332)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_18eaac4936a00332)]
    #[bench::zero_run(args = (7usize), setup = setup_native_18eaac4936a00332)]
    #[bench::space_run(args = (8usize), setup = setup_native_18eaac4936a00332)]
    #[bench::newline_run(args = (9usize), setup = setup_native_18eaac4936a00332)]
    #[bench::alternating(args = (10usize), setup = setup_native_18eaac4936a00332)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_18eaac4936a00332)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_18eaac4936a00332)]
    fn native_18eaac4936a00332(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_18eaac4936a00332"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18eaac4936a00332(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_18EAAC4936A00332,
        GROUP_NAME,
        "count_rust_beval_w_18eaac4936a00332"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_18eaac4936a00332)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18eaac4936a00332)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18eaac4936a00332)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18eaac4936a00332)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18eaac4936a00332)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18eaac4936a00332)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18eaac4936a00332)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18eaac4936a00332)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18eaac4936a00332)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18eaac4936a00332)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18eaac4936a00332)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18eaac4936a00332)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18eaac4936a00332)]
    fn rust_18eaac4936a00332(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18eaac4936a00332"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18eaac4936a00332(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18EAAC4936A00332,
        GROUP_NAME,
        "count_rust_beval_w_18eaac4936a00332"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18eaac4936a00332)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18eaac4936a00332)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18eaac4936a00332)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18eaac4936a00332)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18eaac4936a00332)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18eaac4936a00332)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18eaac4936a00332)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18eaac4936a00332)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18eaac4936a00332)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18eaac4936a00332)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18eaac4936a00332)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18eaac4936a00332)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18eaac4936a00332)]
    fn reference_18eaac4936a00332(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18eaac4936a00332"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8f57f9df7eab419f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8F57F9DF7EAB419F,
        GROUP_NAME,
        "count_rust_brelay_8f57f9df7eab419f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8f57f9df7eab419f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8f57f9df7eab419f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8f57f9df7eab419f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8f57f9df7eab419f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8f57f9df7eab419f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8f57f9df7eab419f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8f57f9df7eab419f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8f57f9df7eab419f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8f57f9df7eab419f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8f57f9df7eab419f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8f57f9df7eab419f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8f57f9df7eab419f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8f57f9df7eab419f)]
    fn rust_8f57f9df7eab419f(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8f57f9df7eab419f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f57f9df7eab419f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F57F9DF7EAB419F,
        GROUP_NAME,
        "count_rust_brelay_8f57f9df7eab419f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f57f9df7eab419f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f57f9df7eab419f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f57f9df7eab419f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f57f9df7eab419f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f57f9df7eab419f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f57f9df7eab419f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f57f9df7eab419f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f57f9df7eab419f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f57f9df7eab419f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f57f9df7eab419f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f57f9df7eab419f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f57f9df7eab419f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f57f9df7eab419f)]
    fn reference_8f57f9df7eab419f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f57f9df7eab419f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17c20303c00d703a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_17C20303C00D703A, GROUP_NAME, "count_rust_bto_17c20303c00d703a")]
    #[bench::empty(args = (0usize), setup = setup_rust_17c20303c00d703a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17c20303c00d703a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17c20303c00d703a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17c20303c00d703a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17c20303c00d703a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17c20303c00d703a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17c20303c00d703a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17c20303c00d703a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17c20303c00d703a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17c20303c00d703a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17c20303c00d703a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17c20303c00d703a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17c20303c00d703a)]
    fn rust_17c20303c00d703a(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17c20303c00d703a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17c20303c00d703a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17C20303C00D703A,
        GROUP_NAME,
        "count_rust_bto_17c20303c00d703a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17c20303c00d703a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17c20303c00d703a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17c20303c00d703a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17c20303c00d703a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17c20303c00d703a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17c20303c00d703a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17c20303c00d703a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17c20303c00d703a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17c20303c00d703a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17c20303c00d703a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17c20303c00d703a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17c20303c00d703a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17c20303c00d703a)]
    fn reference_17c20303c00d703a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17c20303c00d703a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_370b7328eb521080(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_370B7328EB521080,
        GROUP_NAME,
        "count_pcre_bjoin_s_w_370b7328eb521080"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_370b7328eb521080)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_370b7328eb521080)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_370b7328eb521080)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_370b7328eb521080)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_370b7328eb521080)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_370b7328eb521080)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_370b7328eb521080)]
    #[bench::zero_run(args = (7usize), setup = setup_native_370b7328eb521080)]
    #[bench::space_run(args = (8usize), setup = setup_native_370b7328eb521080)]
    #[bench::newline_run(args = (9usize), setup = setup_native_370b7328eb521080)]
    #[bench::alternating(args = (10usize), setup = setup_native_370b7328eb521080)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_370b7328eb521080)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_370b7328eb521080)]
    fn native_370b7328eb521080(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_370b7328eb521080"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_370b7328eb521080(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_370B7328EB521080,
        GROUP_NAME,
        "count_rust_bjoin_s_w_370b7328eb521080"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_370b7328eb521080)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_370b7328eb521080)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_370b7328eb521080)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_370b7328eb521080)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_370b7328eb521080)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_370b7328eb521080)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_370b7328eb521080)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_370b7328eb521080)]
    #[bench::space_run(args = (8usize), setup = setup_rust_370b7328eb521080)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_370b7328eb521080)]
    #[bench::alternating(args = (10usize), setup = setup_rust_370b7328eb521080)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_370b7328eb521080)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_370b7328eb521080)]
    fn rust_370b7328eb521080(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_370b7328eb521080"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_370b7328eb521080(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_370B7328EB521080,
        GROUP_NAME,
        "count_rust_bjoin_s_w_370b7328eb521080"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_370b7328eb521080)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_370b7328eb521080)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_370b7328eb521080)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_370b7328eb521080)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_370b7328eb521080)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_370b7328eb521080)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_370b7328eb521080)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_370b7328eb521080)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_370b7328eb521080)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_370b7328eb521080)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_370b7328eb521080)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_370b7328eb521080)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_370b7328eb521080)]
    fn reference_370b7328eb521080(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_370b7328eb521080"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a367810e2d0d8214(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A367810E2D0D8214,
        GROUP_NAME,
        "count_pcre_bfrom_s_w_a367810e2d0d8214"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a367810e2d0d8214)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a367810e2d0d8214)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a367810e2d0d8214)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a367810e2d0d8214)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a367810e2d0d8214)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a367810e2d0d8214)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a367810e2d0d8214)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a367810e2d0d8214)]
    #[bench::space_run(args = (8usize), setup = setup_native_a367810e2d0d8214)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a367810e2d0d8214)]
    #[bench::alternating(args = (10usize), setup = setup_native_a367810e2d0d8214)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a367810e2d0d8214)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a367810e2d0d8214)]
    fn native_a367810e2d0d8214(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a367810e2d0d8214"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a367810e2d0d8214(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A367810E2D0D8214,
        GROUP_NAME,
        "count_rust_bfrom_s_w_a367810e2d0d8214"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a367810e2d0d8214)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a367810e2d0d8214)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a367810e2d0d8214)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a367810e2d0d8214)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a367810e2d0d8214)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a367810e2d0d8214)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a367810e2d0d8214)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a367810e2d0d8214)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a367810e2d0d8214)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a367810e2d0d8214)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a367810e2d0d8214)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a367810e2d0d8214)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a367810e2d0d8214)]
    fn rust_a367810e2d0d8214(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a367810e2d0d8214"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a367810e2d0d8214(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A367810E2D0D8214,
        GROUP_NAME,
        "count_rust_bfrom_s_w_a367810e2d0d8214"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a367810e2d0d8214)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a367810e2d0d8214)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a367810e2d0d8214)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a367810e2d0d8214)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a367810e2d0d8214)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a367810e2d0d8214)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a367810e2d0d8214)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a367810e2d0d8214)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a367810e2d0d8214)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a367810e2d0d8214)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a367810e2d0d8214)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a367810e2d0d8214)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a367810e2d0d8214)]
    fn reference_a367810e2d0d8214(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a367810e2d0d8214"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd4c565d031087e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FD4C565D031087E3,
        GROUP_NAME,
        "count_rust_bscantime_d_fd4c565d031087e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fd4c565d031087e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd4c565d031087e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd4c565d031087e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd4c565d031087e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd4c565d031087e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd4c565d031087e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd4c565d031087e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd4c565d031087e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd4c565d031087e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd4c565d031087e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd4c565d031087e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd4c565d031087e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd4c565d031087e3)]
    fn rust_fd4c565d031087e3(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd4c565d031087e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd4c565d031087e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD4C565D031087E3,
        GROUP_NAME,
        "count_rust_bscantime_d_fd4c565d031087e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd4c565d031087e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd4c565d031087e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd4c565d031087e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd4c565d031087e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd4c565d031087e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd4c565d031087e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd4c565d031087e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd4c565d031087e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd4c565d031087e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd4c565d031087e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd4c565d031087e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd4c565d031087e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd4c565d031087e3)]
    fn reference_fd4c565d031087e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd4c565d031087e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a5b0789dd0d5fe34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A5B0789DD0D5FE34,
        GROUP_NAME,
        "count_rust_bclass_s_w_test_a5b0789dd0d5fe34"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a5b0789dd0d5fe34)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a5b0789dd0d5fe34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a5b0789dd0d5fe34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a5b0789dd0d5fe34)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a5b0789dd0d5fe34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a5b0789dd0d5fe34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a5b0789dd0d5fe34)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a5b0789dd0d5fe34)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a5b0789dd0d5fe34)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a5b0789dd0d5fe34)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a5b0789dd0d5fe34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a5b0789dd0d5fe34)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a5b0789dd0d5fe34)]
    fn rust_a5b0789dd0d5fe34(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a5b0789dd0d5fe34"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a5b0789dd0d5fe34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A5B0789DD0D5FE34,
        GROUP_NAME,
        "count_rust_bclass_s_w_test_a5b0789dd0d5fe34"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a5b0789dd0d5fe34)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a5b0789dd0d5fe34)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a5b0789dd0d5fe34)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a5b0789dd0d5fe34)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a5b0789dd0d5fe34)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a5b0789dd0d5fe34)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a5b0789dd0d5fe34)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a5b0789dd0d5fe34)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a5b0789dd0d5fe34)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a5b0789dd0d5fe34)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a5b0789dd0d5fe34)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a5b0789dd0d5fe34)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a5b0789dd0d5fe34)]
    fn reference_a5b0789dd0d5fe34(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a5b0789dd0d5fe34"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_82d15d575748f440(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_82D15D575748F440,
        GROUP_NAME,
        "count_rust_bfirephp_d_d_b_82d15d575748f440"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_82d15d575748f440)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_82d15d575748f440)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_82d15d575748f440)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_82d15d575748f440)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_82d15d575748f440)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_82d15d575748f440)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_82d15d575748f440)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_82d15d575748f440)]
    #[bench::space_run(args = (8usize), setup = setup_rust_82d15d575748f440)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_82d15d575748f440)]
    #[bench::alternating(args = (10usize), setup = setup_rust_82d15d575748f440)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_82d15d575748f440)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_82d15d575748f440)]
    fn rust_82d15d575748f440(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_82d15d575748f440"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_82d15d575748f440(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_82D15D575748F440,
        GROUP_NAME,
        "count_rust_bfirephp_d_d_b_82d15d575748f440"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_82d15d575748f440)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_82d15d575748f440)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_82d15d575748f440)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_82d15d575748f440)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_82d15d575748f440)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_82d15d575748f440)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_82d15d575748f440)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_82d15d575748f440)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_82d15d575748f440)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_82d15d575748f440)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_82d15d575748f440)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_82d15d575748f440)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_82d15d575748f440)]
    fn reference_82d15d575748f440(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_82d15d575748f440"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c9ddbf6a20584577(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C9DDBF6A20584577,
        GROUP_NAME,
        "count_rust_bname_s_id_s_c9ddbf6a20584577"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c9ddbf6a20584577)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c9ddbf6a20584577)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c9ddbf6a20584577)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c9ddbf6a20584577)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c9ddbf6a20584577)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c9ddbf6a20584577)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c9ddbf6a20584577)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c9ddbf6a20584577)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c9ddbf6a20584577)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c9ddbf6a20584577)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c9ddbf6a20584577)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c9ddbf6a20584577)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c9ddbf6a20584577)]
    fn rust_c9ddbf6a20584577(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c9ddbf6a20584577"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c9ddbf6a20584577(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C9DDBF6A20584577,
        GROUP_NAME,
        "count_rust_bname_s_id_s_c9ddbf6a20584577"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c9ddbf6a20584577)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c9ddbf6a20584577)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c9ddbf6a20584577)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c9ddbf6a20584577)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c9ddbf6a20584577)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c9ddbf6a20584577)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c9ddbf6a20584577)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c9ddbf6a20584577)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c9ddbf6a20584577)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c9ddbf6a20584577)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c9ddbf6a20584577)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c9ddbf6a20584577)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c9ddbf6a20584577)]
    fn reference_c9ddbf6a20584577(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c9ddbf6a20584577"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ec7709df8cd6476(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1EC7709DF8CD6476,
        GROUP_NAME,
        "count_rust_bexecuteglobal_s_1_20_1ec7709df8cd6476"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ec7709df8cd6476)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ec7709df8cd6476)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ec7709df8cd6476)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ec7709df8cd6476)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ec7709df8cd6476)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ec7709df8cd6476)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ec7709df8cd6476)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ec7709df8cd6476)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ec7709df8cd6476)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ec7709df8cd6476)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ec7709df8cd6476)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ec7709df8cd6476)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ec7709df8cd6476)]
    fn rust_1ec7709df8cd6476(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ec7709df8cd6476"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ec7709df8cd6476(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1EC7709DF8CD6476,
        GROUP_NAME,
        "count_rust_bexecuteglobal_s_1_20_1ec7709df8cd6476"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ec7709df8cd6476)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ec7709df8cd6476)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ec7709df8cd6476)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ec7709df8cd6476)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ec7709df8cd6476)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ec7709df8cd6476)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ec7709df8cd6476)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ec7709df8cd6476)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ec7709df8cd6476)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ec7709df8cd6476)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ec7709df8cd6476)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ec7709df8cd6476)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ec7709df8cd6476)]
    fn reference_1ec7709df8cd6476(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ec7709df8cd6476"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4393f29bce9bda7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4393F29BCE9BDA7D,
        GROUP_NAME,
        "count_rust_bexecute_s_1_20_4393f29bce9bda7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4393f29bce9bda7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4393f29bce9bda7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4393f29bce9bda7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4393f29bce9bda7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4393f29bce9bda7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4393f29bce9bda7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4393f29bce9bda7d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4393f29bce9bda7d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4393f29bce9bda7d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4393f29bce9bda7d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4393f29bce9bda7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4393f29bce9bda7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4393f29bce9bda7d)]
    fn rust_4393f29bce9bda7d(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4393f29bce9bda7d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4393f29bce9bda7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4393F29BCE9BDA7D,
        GROUP_NAME,
        "count_rust_bexecute_s_1_20_4393f29bce9bda7d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4393f29bce9bda7d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4393f29bce9bda7d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4393f29bce9bda7d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4393f29bce9bda7d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4393f29bce9bda7d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4393f29bce9bda7d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4393f29bce9bda7d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4393f29bce9bda7d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4393f29bce9bda7d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4393f29bce9bda7d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4393f29bce9bda7d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4393f29bce9bda7d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4393f29bce9bda7d)]
    fn reference_4393f29bce9bda7d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4393f29bce9bda7d"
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
                criterion::BenchmarkId::new(NATIVE_7DCCDD2CDE68EF18.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7dccdd2cde68ef18(regime);
                    bencher.iter(|| native_7dccdd2cde68ef18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7DCCDD2CDE68EF18.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7dccdd2cde68ef18(regime);
                    bencher.iter(|| rust_7dccdd2cde68ef18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7DCCDD2CDE68EF18.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7dccdd2cde68ef18(regime);
                    bencher.iter(|| reference_7dccdd2cde68ef18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CA60EDE64E7DFCBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ca60ede64e7dfcbb(regime);
                    bencher.iter(|| native_ca60ede64e7dfcbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA60EDE64E7DFCBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca60ede64e7dfcbb(regime);
                    bencher.iter(|| rust_ca60ede64e7dfcbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA60EDE64E7DFCBB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca60ede64e7dfcbb(regime);
                    bencher.iter(|| reference_ca60ede64e7dfcbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_42460CDC61BC523C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_42460cdc61bc523c(regime);
                    bencher.iter(|| native_42460cdc61bc523c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_42460CDC61BC523C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_42460cdc61bc523c(regime);
                    bencher.iter(|| rust_42460cdc61bc523c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_42460CDC61BC523C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_42460cdc61bc523c(regime);
                    bencher.iter(|| reference_42460cdc61bc523c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_465006EFE6816470.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_465006efe6816470(regime);
                    bencher.iter(|| rust_465006efe6816470(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_465006EFE6816470.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_465006efe6816470(regime);
                    bencher.iter(|| reference_465006efe6816470(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_27B26CBBC54AB121.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_27b26cbbc54ab121(regime);
                    bencher.iter(|| native_27b26cbbc54ab121(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_27B26CBBC54AB121.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_27b26cbbc54ab121(regime);
                    bencher.iter(|| rust_27b26cbbc54ab121(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_27B26CBBC54AB121.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_27b26cbbc54ab121(regime);
                    bencher.iter(|| reference_27b26cbbc54ab121(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_20EB04B3343F5489.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_20eb04b3343f5489(regime);
                    bencher.iter(|| native_20eb04b3343f5489(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20EB04B3343F5489.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20eb04b3343f5489(regime);
                    bencher.iter(|| rust_20eb04b3343f5489(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20EB04B3343F5489.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20eb04b3343f5489(regime);
                    bencher.iter(|| reference_20eb04b3343f5489(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_083C65F1C1D6C70E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_083c65f1c1d6c70e(regime);
                    bencher.iter(|| native_083c65f1c1d6c70e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_083C65F1C1D6C70E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_083c65f1c1d6c70e(regime);
                    bencher.iter(|| rust_083c65f1c1d6c70e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_083C65F1C1D6C70E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_083c65f1c1d6c70e(regime);
                    bencher.iter(|| reference_083c65f1c1d6c70e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8C0539CD68C1176F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8c0539cd68c1176f(regime);
                    bencher.iter(|| native_8c0539cd68c1176f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C0539CD68C1176F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c0539cd68c1176f(regime);
                    bencher.iter(|| rust_8c0539cd68c1176f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C0539CD68C1176F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c0539cd68c1176f(regime);
                    bencher.iter(|| reference_8c0539cd68c1176f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7F4928637FFCD390.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7f4928637ffcd390(regime);
                    bencher.iter(|| native_7f4928637ffcd390(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F4928637FFCD390.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f4928637ffcd390(regime);
                    bencher.iter(|| rust_7f4928637ffcd390(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F4928637FFCD390.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f4928637ffcd390(regime);
                    bencher.iter(|| reference_7f4928637ffcd390(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4030C0D66A98F34B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4030c0d66a98f34b(regime);
                    bencher.iter(|| native_4030c0d66a98f34b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4030C0D66A98F34B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4030c0d66a98f34b(regime);
                    bencher.iter(|| rust_4030c0d66a98f34b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4030C0D66A98F34B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4030c0d66a98f34b(regime);
                    bencher.iter(|| reference_4030c0d66a98f34b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_773CA728FF53E66B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_773ca728ff53e66b(regime);
                    bencher.iter(|| native_773ca728ff53e66b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_773CA728FF53E66B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_773ca728ff53e66b(regime);
                    bencher.iter(|| rust_773ca728ff53e66b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_773CA728FF53E66B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_773ca728ff53e66b(regime);
                    bencher.iter(|| reference_773ca728ff53e66b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C7FF41DCB4B7DE46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c7ff41dcb4b7de46(regime);
                    bencher.iter(|| native_c7ff41dcb4b7de46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C7FF41DCB4B7DE46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c7ff41dcb4b7de46(regime);
                    bencher.iter(|| rust_c7ff41dcb4b7de46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C7FF41DCB4B7DE46.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c7ff41dcb4b7de46(regime);
                    bencher.iter(|| reference_c7ff41dcb4b7de46(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FB080C8A66F49248.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fb080c8a66f49248(regime);
                    bencher.iter(|| native_fb080c8a66f49248(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB080C8A66F49248.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb080c8a66f49248(regime);
                    bencher.iter(|| rust_fb080c8a66f49248(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB080C8A66F49248.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb080c8a66f49248(regime);
                    bencher.iter(|| reference_fb080c8a66f49248(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DDE112D81762C4AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dde112d81762c4ae(regime);
                    bencher.iter(|| rust_dde112d81762c4ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DDE112D81762C4AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dde112d81762c4ae(regime);
                    bencher.iter(|| reference_dde112d81762c4ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0E71EA32CFAF0E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0e71ea32cfaf0e5(regime);
                    bencher.iter(|| rust_a0e71ea32cfaf0e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0E71EA32CFAF0E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0e71ea32cfaf0e5(regime);
                    bencher.iter(|| reference_a0e71ea32cfaf0e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5F6372730BFC37D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5f6372730bfc37d5(regime);
                    bencher.iter(|| native_5f6372730bfc37d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F6372730BFC37D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f6372730bfc37d5(regime);
                    bencher.iter(|| rust_5f6372730bfc37d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F6372730BFC37D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f6372730bfc37d5(regime);
                    bencher.iter(|| reference_5f6372730bfc37d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF09420B49FA5167.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af09420b49fa5167(regime);
                    bencher.iter(|| native_af09420b49fa5167(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF09420B49FA5167.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af09420b49fa5167(regime);
                    bencher.iter(|| rust_af09420b49fa5167(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF09420B49FA5167.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af09420b49fa5167(regime);
                    bencher.iter(|| reference_af09420b49fa5167(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_852022461F89D427.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_852022461f89d427(regime);
                    bencher.iter(|| rust_852022461f89d427(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_852022461F89D427.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_852022461f89d427(regime);
                    bencher.iter(|| reference_852022461f89d427(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DDF215904E63159E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ddf215904e63159e(regime);
                    bencher.iter(|| rust_ddf215904e63159e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DDF215904E63159E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ddf215904e63159e(regime);
                    bencher.iter(|| reference_ddf215904e63159e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B7016D6401BEC4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b7016d6401bec4c(regime);
                    bencher.iter(|| rust_1b7016d6401bec4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B7016D6401BEC4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b7016d6401bec4c(regime);
                    bencher.iter(|| reference_1b7016d6401bec4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1BB36BB4DD6AAD08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1bb36bb4dd6aad08(regime);
                    bencher.iter(|| rust_1bb36bb4dd6aad08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1BB36BB4DD6AAD08.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1bb36bb4dd6aad08(regime);
                    bencher.iter(|| reference_1bb36bb4dd6aad08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_18EAAC4936A00332.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_18eaac4936a00332(regime);
                    bencher.iter(|| native_18eaac4936a00332(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18EAAC4936A00332.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18eaac4936a00332(regime);
                    bencher.iter(|| rust_18eaac4936a00332(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18EAAC4936A00332.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18eaac4936a00332(regime);
                    bencher.iter(|| reference_18eaac4936a00332(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8F57F9DF7EAB419F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8f57f9df7eab419f(regime);
                    bencher.iter(|| rust_8f57f9df7eab419f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F57F9DF7EAB419F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f57f9df7eab419f(regime);
                    bencher.iter(|| reference_8f57f9df7eab419f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17C20303C00D703A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17c20303c00d703a(regime);
                    bencher.iter(|| rust_17c20303c00d703a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17C20303C00D703A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17c20303c00d703a(regime);
                    bencher.iter(|| reference_17c20303c00d703a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_370B7328EB521080.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_370b7328eb521080(regime);
                    bencher.iter(|| native_370b7328eb521080(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_370B7328EB521080.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_370b7328eb521080(regime);
                    bencher.iter(|| rust_370b7328eb521080(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_370B7328EB521080.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_370b7328eb521080(regime);
                    bencher.iter(|| reference_370b7328eb521080(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A367810E2D0D8214.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a367810e2d0d8214(regime);
                    bencher.iter(|| native_a367810e2d0d8214(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A367810E2D0D8214.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a367810e2d0d8214(regime);
                    bencher.iter(|| rust_a367810e2d0d8214(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A367810E2D0D8214.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a367810e2d0d8214(regime);
                    bencher.iter(|| reference_a367810e2d0d8214(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD4C565D031087E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd4c565d031087e3(regime);
                    bencher.iter(|| rust_fd4c565d031087e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD4C565D031087E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd4c565d031087e3(regime);
                    bencher.iter(|| reference_fd4c565d031087e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A5B0789DD0D5FE34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a5b0789dd0d5fe34(regime);
                    bencher.iter(|| rust_a5b0789dd0d5fe34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A5B0789DD0D5FE34.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a5b0789dd0d5fe34(regime);
                    bencher.iter(|| reference_a5b0789dd0d5fe34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_82D15D575748F440.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_82d15d575748f440(regime);
                    bencher.iter(|| rust_82d15d575748f440(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_82D15D575748F440.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_82d15d575748f440(regime);
                    bencher.iter(|| reference_82d15d575748f440(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C9DDBF6A20584577.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c9ddbf6a20584577(regime);
                    bencher.iter(|| rust_c9ddbf6a20584577(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C9DDBF6A20584577.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c9ddbf6a20584577(regime);
                    bencher.iter(|| reference_c9ddbf6a20584577(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1EC7709DF8CD6476.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ec7709df8cd6476(regime);
                    bencher.iter(|| rust_1ec7709df8cd6476(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1EC7709DF8CD6476.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ec7709df8cd6476(regime);
                    bencher.iter(|| reference_1ec7709df8cd6476(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4393F29BCE9BDA7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4393f29bce9bda7d(regime);
                    bencher.iter(|| rust_4393f29bce9bda7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4393F29BCE9BDA7D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4393f29bce9bda7d(regime);
                    bencher.iter(|| reference_4393f29bce9bda7d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_7DCCDD2CDE68EF18 , RUST_7DCCDD2CDE68EF18 , REFERENCE_7DCCDD2CDE68EF18 , NATIVE_CA60EDE64E7DFCBB , RUST_CA60EDE64E7DFCBB , REFERENCE_CA60EDE64E7DFCBB , NATIVE_42460CDC61BC523C , RUST_42460CDC61BC523C , REFERENCE_42460CDC61BC523C , RUST_465006EFE6816470 , REFERENCE_465006EFE6816470 , NATIVE_27B26CBBC54AB121 , RUST_27B26CBBC54AB121 , REFERENCE_27B26CBBC54AB121 , NATIVE_20EB04B3343F5489 , RUST_20EB04B3343F5489 , REFERENCE_20EB04B3343F5489 , NATIVE_083C65F1C1D6C70E , RUST_083C65F1C1D6C70E , REFERENCE_083C65F1C1D6C70E , NATIVE_8C0539CD68C1176F , RUST_8C0539CD68C1176F , REFERENCE_8C0539CD68C1176F , NATIVE_7F4928637FFCD390 , RUST_7F4928637FFCD390 , REFERENCE_7F4928637FFCD390 , NATIVE_4030C0D66A98F34B , RUST_4030C0D66A98F34B , REFERENCE_4030C0D66A98F34B , NATIVE_773CA728FF53E66B , RUST_773CA728FF53E66B , REFERENCE_773CA728FF53E66B , NATIVE_C7FF41DCB4B7DE46 , RUST_C7FF41DCB4B7DE46 , REFERENCE_C7FF41DCB4B7DE46 , NATIVE_FB080C8A66F49248 , RUST_FB080C8A66F49248 , REFERENCE_FB080C8A66F49248 , RUST_DDE112D81762C4AE , REFERENCE_DDE112D81762C4AE , RUST_A0E71EA32CFAF0E5 , REFERENCE_A0E71EA32CFAF0E5 , NATIVE_5F6372730BFC37D5 , RUST_5F6372730BFC37D5 , REFERENCE_5F6372730BFC37D5 , NATIVE_AF09420B49FA5167 , RUST_AF09420B49FA5167 , REFERENCE_AF09420B49FA5167 , RUST_852022461F89D427 , REFERENCE_852022461F89D427 , RUST_DDF215904E63159E , REFERENCE_DDF215904E63159E , RUST_1B7016D6401BEC4C , REFERENCE_1B7016D6401BEC4C , RUST_1BB36BB4DD6AAD08 , REFERENCE_1BB36BB4DD6AAD08 , NATIVE_18EAAC4936A00332 , RUST_18EAAC4936A00332 , REFERENCE_18EAAC4936A00332 , RUST_8F57F9DF7EAB419F , REFERENCE_8F57F9DF7EAB419F , RUST_17C20303C00D703A , REFERENCE_17C20303C00D703A , NATIVE_370B7328EB521080 , RUST_370B7328EB521080 , REFERENCE_370B7328EB521080 , NATIVE_A367810E2D0D8214 , RUST_A367810E2D0D8214 , REFERENCE_A367810E2D0D8214 , RUST_FD4C565D031087E3 , REFERENCE_FD4C565D031087E3 , RUST_A5B0789DD0D5FE34 , REFERENCE_A5B0789DD0D5FE34 , RUST_82D15D575748F440 , REFERENCE_82D15D575748F440 , RUST_C9DDBF6A20584577 , REFERENCE_C9DDBF6A20584577 , RUST_1EC7709DF8CD6476 , REFERENCE_1EC7709DF8CD6476 , RUST_4393F29BCE9BDA7D , REFERENCE_4393F29BCE9BDA7D] , } , } ,);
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
