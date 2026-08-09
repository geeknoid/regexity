//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_ascii_anchored_010";
regexity::regex!(Native0, "\\.([a-z0-9]+)$", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\.([a-z0-9]+)$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "module-([a-z0-9_-]+)-([a-z0-9]+)$", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "module-([a-z0-9_-]+)-([a-z0-9]+)$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "module-([a-z0-9_-]+)-([a-z0-9_]+)$",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "module-([a-z0-9_-]+)-([a-z0-9_]+)$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\{([0-9]+)\\}$", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\{([0-9]+)\\}$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\(MODSEQ ([0-9]+)\\)$", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\(MODSEQ ([0-9]+)\\)$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\[([0-9]+)\\]$", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\[([0-9]+)\\]$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\{([0-9]+)\\}\\r\\n$", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\{([0-9]+)\\}\\r\\n$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, " \\A for (?:each)? \\z ", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, " \\A for (?:each)? \\z ", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(?i)[*]\\b(IN)([0-9]{0,2})\\b", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(?i)[*]\\b(IN)([0-9]{0,2})\\b", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\.[a-z0-9-]+$", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\.[a-z0-9-]+$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "%[A-Z0-9:._-]+\\z", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "%[A-Z0-9:._-]+\\z", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\.js(\\.es6)?\\z", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\.js(\\.es6)?\\z", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "; ?(KFTHWA) Build\\b", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "; ?(KFTHWA) Build\\b", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "; ?(Kindle) Build\\b", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "; ?(Kindle) Build\\b", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "; ?(KFTHWI) Build\\b", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "; ?(KFTHWI) Build\\b", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "; ?(KFJWI) Build\\b", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "; ?(KFJWI) Build\\b", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "; ?(KFAPWA) Build\\b", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "; ?(KFAPWA) Build\\b", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "; ?(KFAPWI) Build\\b", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "; ?(KFAPWI) Build\\b", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "; ?(KFTT) Build\\b", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "; ?(KFTT) Build\\b", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "; ?(KFJWA) Build\\b", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "; ?(KFJWA) Build\\b", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "; ?(KFSOWI) Build\\b", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "; ?(KFSOWI) Build\\b", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "/releases/latest/?$", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "/releases/latest/?$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
static ENTRIES: [support::Entry; 22usize] = [
    support::Entry {
        local: 0usize,
        index: 6626usize,
        id: "40725cb9e2634839",
        pattern: "\\.([a-z0-9]+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_utils.php",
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
        index: 13556usize,
        id: "09e314eacf77271f",
        pattern: "module-([a-z0-9_-]+)-([a-z0-9]+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Meta.php",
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
        index: 13557usize,
        id: "cd5a2d8cbc9029d2",
        pattern: "module-([a-z0-9_-]+)-([a-z0-9_]+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Dispatcher.php",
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
        index: 8460usize,
        id: "03486eec06b1a7d9",
        pattern: "\\{([0-9]+)\\}$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 6508usize,
        id: "24e1a71c69cdc8ab",
        pattern: "\\(MODSEQ ([0-9]+)\\)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_result_index.php",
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
        index: 7340usize,
        id: "956839a61e6d1819",
        pattern: "\\[([0-9]+)\\]$",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Database/Query/Grammars/SqlServerGrammar.php",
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
        index: 8462usize,
        id: "fe5e16c5babfd175",
        pattern: "\\{([0-9]+)\\}\\r\\n$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 204usize,
        id: "774d31a0b1debc35",
        pattern: " \\A for (?:each)? \\z ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/Subroutines/RequireArgUnpacking.pm",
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
        index: 1484usize,
        id: "9430a9a6d93a353f",
        pattern: "(?i)[*]\\b(IN)([0-9]{0,2})\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/barrettotte/vscode-ibmi-languages/blob/49a32800fb6dc5c6fb89349156e32320f6c978f3/syntaxes/mi.tmLanguage.json",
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
        index: 6682usize,
        id: "15fc1033ae4100bb",
        pattern: "\\.[a-z0-9-]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube.php",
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
        index: 397usize,
        id: "4ca9a8473d0da429",
        pattern: "%[A-Z0-9:._-]+\\z",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/lib/Mail/SpamAssassin/NetSet.pm",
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
        index: 6737usize,
        id: "c26384fcb11964ca",
        pattern: "\\.js(\\.es6)?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/pretty_text.rb",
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
        index: 3759usize,
        id: "045159039c091a59",
        pattern: "; ?(KFTHWA) Build\\b",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 3762usize,
        id: "2b7b4841b0a0d8dd",
        pattern: "; ?(Kindle) Build\\b",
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
        index: 3760usize,
        id: "53ae824ec28b58b1",
        pattern: "; ?(KFTHWI) Build\\b",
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
        index: 3755usize,
        id: "74bb213868eea0eb",
        pattern: "; ?(KFJWI) Build\\b",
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
        index: 3752usize,
        id: "9e1b1816e5e42422",
        pattern: "; ?(KFAPWA) Build\\b",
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
        index: 3753usize,
        id: "9e9fc60b95158faa",
        pattern: "; ?(KFAPWI) Build\\b",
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
        index: 3761usize,
        id: "a037d1cc20b695a1",
        pattern: "; ?(KFTT) Build\\b",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 3754usize,
        id: "dba850db06ee9de3",
        pattern: "; ?(KFJWA) Build\\b",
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
        index: 3758usize,
        id: "f7975b75ba0ecc1f",
        pattern: "; ?(KFSOWI) Build\\b",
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
        index: 3648usize,
        id: "2a4d160910deabbc",
        pattern: "/releases/latest/?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/livecheck/strategy/git.rb",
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
];
mod measurements {
    use super::*;
    fn setup_native_40725cb9e2634839(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_40725CB9E2634839,
        GROUP_NAME,
        "count_pcre_a_z0_9_40725cb9e2634839"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_40725cb9e2634839)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_40725cb9e2634839)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_40725cb9e2634839)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_40725cb9e2634839)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_40725cb9e2634839)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_40725cb9e2634839)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_40725cb9e2634839)]
    #[bench::zero_run(args = (7usize), setup = setup_native_40725cb9e2634839)]
    #[bench::space_run(args = (8usize), setup = setup_native_40725cb9e2634839)]
    #[bench::newline_run(args = (9usize), setup = setup_native_40725cb9e2634839)]
    #[bench::alternating(args = (10usize), setup = setup_native_40725cb9e2634839)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_40725cb9e2634839)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_40725cb9e2634839)]
    fn native_40725cb9e2634839(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_40725cb9e2634839"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40725cb9e2634839(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_40725CB9E2634839,
        GROUP_NAME,
        "count_rust_a_z0_9_40725cb9e2634839"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_40725cb9e2634839)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40725cb9e2634839)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40725cb9e2634839)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40725cb9e2634839)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40725cb9e2634839)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40725cb9e2634839)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40725cb9e2634839)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40725cb9e2634839)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40725cb9e2634839)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40725cb9e2634839)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40725cb9e2634839)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40725cb9e2634839)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40725cb9e2634839)]
    fn rust_40725cb9e2634839(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40725cb9e2634839"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40725cb9e2634839(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40725CB9E2634839,
        GROUP_NAME,
        "count_rust_a_z0_9_40725cb9e2634839"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40725cb9e2634839)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40725cb9e2634839)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40725cb9e2634839)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40725cb9e2634839)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40725cb9e2634839)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40725cb9e2634839)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40725cb9e2634839)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40725cb9e2634839)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40725cb9e2634839)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40725cb9e2634839)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40725cb9e2634839)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40725cb9e2634839)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40725cb9e2634839)]
    fn reference_40725cb9e2634839(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40725cb9e2634839"
        );
        std::hint::black_box(result)
    }
    fn setup_native_09e314eacf77271f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_09E314EACF77271F,
        GROUP_NAME,
        "count_pcre_module_a_z0_9_09e314eacf77271f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_09e314eacf77271f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09e314eacf77271f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09e314eacf77271f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09e314eacf77271f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09e314eacf77271f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09e314eacf77271f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09e314eacf77271f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09e314eacf77271f)]
    #[bench::space_run(args = (8usize), setup = setup_native_09e314eacf77271f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09e314eacf77271f)]
    #[bench::alternating(args = (10usize), setup = setup_native_09e314eacf77271f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09e314eacf77271f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09e314eacf77271f)]
    fn native_09e314eacf77271f(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09e314eacf77271f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09e314eacf77271f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09E314EACF77271F,
        GROUP_NAME,
        "count_rust_module_a_z0_9_09e314eacf77271f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09e314eacf77271f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09e314eacf77271f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09e314eacf77271f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09e314eacf77271f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09e314eacf77271f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09e314eacf77271f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09e314eacf77271f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09e314eacf77271f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09e314eacf77271f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09e314eacf77271f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09e314eacf77271f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09e314eacf77271f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09e314eacf77271f)]
    fn rust_09e314eacf77271f(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09e314eacf77271f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09e314eacf77271f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09E314EACF77271F,
        GROUP_NAME,
        "count_rust_module_a_z0_9_09e314eacf77271f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09e314eacf77271f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09e314eacf77271f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09e314eacf77271f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09e314eacf77271f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09e314eacf77271f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09e314eacf77271f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09e314eacf77271f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09e314eacf77271f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09e314eacf77271f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09e314eacf77271f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09e314eacf77271f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09e314eacf77271f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09e314eacf77271f)]
    fn reference_09e314eacf77271f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09e314eacf77271f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cd5a2d8cbc9029d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CD5A2D8CBC9029D2,
        GROUP_NAME,
        "count_pcre_module_a_z0_9_cd5a2d8cbc9029d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cd5a2d8cbc9029d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cd5a2d8cbc9029d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cd5a2d8cbc9029d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cd5a2d8cbc9029d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cd5a2d8cbc9029d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cd5a2d8cbc9029d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cd5a2d8cbc9029d2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cd5a2d8cbc9029d2)]
    #[bench::space_run(args = (8usize), setup = setup_native_cd5a2d8cbc9029d2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cd5a2d8cbc9029d2)]
    #[bench::alternating(args = (10usize), setup = setup_native_cd5a2d8cbc9029d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cd5a2d8cbc9029d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cd5a2d8cbc9029d2)]
    fn native_cd5a2d8cbc9029d2(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cd5a2d8cbc9029d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd5a2d8cbc9029d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CD5A2D8CBC9029D2,
        GROUP_NAME,
        "count_rust_module_a_z0_9_cd5a2d8cbc9029d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cd5a2d8cbc9029d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd5a2d8cbc9029d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd5a2d8cbc9029d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd5a2d8cbc9029d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd5a2d8cbc9029d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd5a2d8cbc9029d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd5a2d8cbc9029d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd5a2d8cbc9029d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd5a2d8cbc9029d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd5a2d8cbc9029d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd5a2d8cbc9029d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd5a2d8cbc9029d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd5a2d8cbc9029d2)]
    fn rust_cd5a2d8cbc9029d2(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd5a2d8cbc9029d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd5a2d8cbc9029d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD5A2D8CBC9029D2,
        GROUP_NAME,
        "count_rust_module_a_z0_9_cd5a2d8cbc9029d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd5a2d8cbc9029d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd5a2d8cbc9029d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd5a2d8cbc9029d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd5a2d8cbc9029d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd5a2d8cbc9029d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd5a2d8cbc9029d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd5a2d8cbc9029d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd5a2d8cbc9029d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd5a2d8cbc9029d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd5a2d8cbc9029d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd5a2d8cbc9029d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd5a2d8cbc9029d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd5a2d8cbc9029d2)]
    fn reference_cd5a2d8cbc9029d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd5a2d8cbc9029d2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_03486eec06b1a7d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_03486EEC06B1A7D9, GROUP_NAME, "count_pcre_0_9_03486eec06b1a7d9")]
    #[bench::empty(args = (0usize), setup = setup_native_03486eec06b1a7d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_03486eec06b1a7d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_03486eec06b1a7d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_03486eec06b1a7d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_03486eec06b1a7d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_03486eec06b1a7d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_03486eec06b1a7d9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_03486eec06b1a7d9)]
    #[bench::space_run(args = (8usize), setup = setup_native_03486eec06b1a7d9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_03486eec06b1a7d9)]
    #[bench::alternating(args = (10usize), setup = setup_native_03486eec06b1a7d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_03486eec06b1a7d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_03486eec06b1a7d9)]
    fn native_03486eec06b1a7d9(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_03486eec06b1a7d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_03486eec06b1a7d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_03486EEC06B1A7D9, GROUP_NAME, "count_rust_0_9_03486eec06b1a7d9")]
    #[bench::empty(args = (0usize), setup = setup_rust_03486eec06b1a7d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03486eec06b1a7d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03486eec06b1a7d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03486eec06b1a7d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03486eec06b1a7d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03486eec06b1a7d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03486eec06b1a7d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03486eec06b1a7d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03486eec06b1a7d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03486eec06b1a7d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03486eec06b1a7d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03486eec06b1a7d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03486eec06b1a7d9)]
    fn rust_03486eec06b1a7d9(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03486eec06b1a7d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03486eec06b1a7d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03486EEC06B1A7D9,
        GROUP_NAME,
        "count_rust_0_9_03486eec06b1a7d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03486eec06b1a7d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03486eec06b1a7d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03486eec06b1a7d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03486eec06b1a7d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03486eec06b1a7d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03486eec06b1a7d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03486eec06b1a7d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03486eec06b1a7d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03486eec06b1a7d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03486eec06b1a7d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03486eec06b1a7d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03486eec06b1a7d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03486eec06b1a7d9)]
    fn reference_03486eec06b1a7d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03486eec06b1a7d9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_24e1a71c69cdc8ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_24E1A71C69CDC8AB,
        GROUP_NAME,
        "count_pcre_modseq_0_9_24e1a71c69cdc8ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_24e1a71c69cdc8ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_24e1a71c69cdc8ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_24e1a71c69cdc8ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_24e1a71c69cdc8ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_24e1a71c69cdc8ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_24e1a71c69cdc8ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_24e1a71c69cdc8ab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_24e1a71c69cdc8ab)]
    #[bench::space_run(args = (8usize), setup = setup_native_24e1a71c69cdc8ab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_24e1a71c69cdc8ab)]
    #[bench::alternating(args = (10usize), setup = setup_native_24e1a71c69cdc8ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_24e1a71c69cdc8ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_24e1a71c69cdc8ab)]
    fn native_24e1a71c69cdc8ab(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_24e1a71c69cdc8ab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_24e1a71c69cdc8ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_24E1A71C69CDC8AB,
        GROUP_NAME,
        "count_rust_modseq_0_9_24e1a71c69cdc8ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_24e1a71c69cdc8ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_24e1a71c69cdc8ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_24e1a71c69cdc8ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_24e1a71c69cdc8ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_24e1a71c69cdc8ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_24e1a71c69cdc8ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_24e1a71c69cdc8ab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_24e1a71c69cdc8ab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_24e1a71c69cdc8ab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_24e1a71c69cdc8ab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_24e1a71c69cdc8ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_24e1a71c69cdc8ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_24e1a71c69cdc8ab)]
    fn rust_24e1a71c69cdc8ab(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_24e1a71c69cdc8ab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_24e1a71c69cdc8ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_24E1A71C69CDC8AB,
        GROUP_NAME,
        "count_rust_modseq_0_9_24e1a71c69cdc8ab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_24e1a71c69cdc8ab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_24e1a71c69cdc8ab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_24e1a71c69cdc8ab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_24e1a71c69cdc8ab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_24e1a71c69cdc8ab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_24e1a71c69cdc8ab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_24e1a71c69cdc8ab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_24e1a71c69cdc8ab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_24e1a71c69cdc8ab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_24e1a71c69cdc8ab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_24e1a71c69cdc8ab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_24e1a71c69cdc8ab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_24e1a71c69cdc8ab)]
    fn reference_24e1a71c69cdc8ab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_24e1a71c69cdc8ab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_956839a61e6d1819(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_956839A61E6D1819, GROUP_NAME, "count_pcre_0_9_956839a61e6d1819")]
    #[bench::empty(args = (0usize), setup = setup_native_956839a61e6d1819)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_956839a61e6d1819)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_956839a61e6d1819)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_956839a61e6d1819)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_956839a61e6d1819)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_956839a61e6d1819)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_956839a61e6d1819)]
    #[bench::zero_run(args = (7usize), setup = setup_native_956839a61e6d1819)]
    #[bench::space_run(args = (8usize), setup = setup_native_956839a61e6d1819)]
    #[bench::newline_run(args = (9usize), setup = setup_native_956839a61e6d1819)]
    #[bench::alternating(args = (10usize), setup = setup_native_956839a61e6d1819)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_956839a61e6d1819)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_956839a61e6d1819)]
    fn native_956839a61e6d1819(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_956839a61e6d1819"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_956839a61e6d1819(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_956839A61E6D1819, GROUP_NAME, "count_rust_0_9_956839a61e6d1819")]
    #[bench::empty(args = (0usize), setup = setup_rust_956839a61e6d1819)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_956839a61e6d1819)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_956839a61e6d1819)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_956839a61e6d1819)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_956839a61e6d1819)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_956839a61e6d1819)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_956839a61e6d1819)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_956839a61e6d1819)]
    #[bench::space_run(args = (8usize), setup = setup_rust_956839a61e6d1819)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_956839a61e6d1819)]
    #[bench::alternating(args = (10usize), setup = setup_rust_956839a61e6d1819)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_956839a61e6d1819)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_956839a61e6d1819)]
    fn rust_956839a61e6d1819(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_956839a61e6d1819"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_956839a61e6d1819(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_956839A61E6D1819,
        GROUP_NAME,
        "count_rust_0_9_956839a61e6d1819"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_956839a61e6d1819)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_956839a61e6d1819)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_956839a61e6d1819)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_956839a61e6d1819)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_956839a61e6d1819)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_956839a61e6d1819)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_956839a61e6d1819)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_956839a61e6d1819)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_956839a61e6d1819)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_956839a61e6d1819)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_956839a61e6d1819)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_956839a61e6d1819)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_956839a61e6d1819)]
    fn reference_956839a61e6d1819(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_956839a61e6d1819"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fe5e16c5babfd175(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FE5E16C5BABFD175,
        GROUP_NAME,
        "count_pcre_0_9_r_n_fe5e16c5babfd175"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fe5e16c5babfd175)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fe5e16c5babfd175)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fe5e16c5babfd175)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fe5e16c5babfd175)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fe5e16c5babfd175)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fe5e16c5babfd175)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fe5e16c5babfd175)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fe5e16c5babfd175)]
    #[bench::space_run(args = (8usize), setup = setup_native_fe5e16c5babfd175)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fe5e16c5babfd175)]
    #[bench::alternating(args = (10usize), setup = setup_native_fe5e16c5babfd175)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fe5e16c5babfd175)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fe5e16c5babfd175)]
    fn native_fe5e16c5babfd175(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fe5e16c5babfd175"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe5e16c5babfd175(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FE5E16C5BABFD175,
        GROUP_NAME,
        "count_rust_0_9_r_n_fe5e16c5babfd175"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fe5e16c5babfd175)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe5e16c5babfd175)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe5e16c5babfd175)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe5e16c5babfd175)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe5e16c5babfd175)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe5e16c5babfd175)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe5e16c5babfd175)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe5e16c5babfd175)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe5e16c5babfd175)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe5e16c5babfd175)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe5e16c5babfd175)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe5e16c5babfd175)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe5e16c5babfd175)]
    fn rust_fe5e16c5babfd175(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe5e16c5babfd175"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe5e16c5babfd175(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE5E16C5BABFD175,
        GROUP_NAME,
        "count_rust_0_9_r_n_fe5e16c5babfd175"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe5e16c5babfd175)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe5e16c5babfd175)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe5e16c5babfd175)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe5e16c5babfd175)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe5e16c5babfd175)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe5e16c5babfd175)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe5e16c5babfd175)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe5e16c5babfd175)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe5e16c5babfd175)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe5e16c5babfd175)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe5e16c5babfd175)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe5e16c5babfd175)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe5e16c5babfd175)]
    fn reference_fe5e16c5babfd175(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe5e16c5babfd175"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_774d31a0b1debc35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_774D31A0B1DEBC35,
        GROUP_NAME,
        "count_rust_a_for_each_z_774d31a0b1debc35"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_774d31a0b1debc35)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_774d31a0b1debc35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_774d31a0b1debc35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_774d31a0b1debc35)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_774d31a0b1debc35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_774d31a0b1debc35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_774d31a0b1debc35)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_774d31a0b1debc35)]
    #[bench::space_run(args = (8usize), setup = setup_rust_774d31a0b1debc35)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_774d31a0b1debc35)]
    #[bench::alternating(args = (10usize), setup = setup_rust_774d31a0b1debc35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_774d31a0b1debc35)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_774d31a0b1debc35)]
    fn rust_774d31a0b1debc35(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_774d31a0b1debc35"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_774d31a0b1debc35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_774D31A0B1DEBC35,
        GROUP_NAME,
        "count_rust_a_for_each_z_774d31a0b1debc35"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_774d31a0b1debc35)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_774d31a0b1debc35)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_774d31a0b1debc35)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_774d31a0b1debc35)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_774d31a0b1debc35)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_774d31a0b1debc35)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_774d31a0b1debc35)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_774d31a0b1debc35)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_774d31a0b1debc35)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_774d31a0b1debc35)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_774d31a0b1debc35)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_774d31a0b1debc35)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_774d31a0b1debc35)]
    fn reference_774d31a0b1debc35(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_774d31a0b1debc35"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9430a9a6d93a353f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9430A9A6D93A353F,
        GROUP_NAME,
        "count_pcre_i_b_in_0_9430a9a6d93a353f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9430a9a6d93a353f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9430a9a6d93a353f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9430a9a6d93a353f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9430a9a6d93a353f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9430a9a6d93a353f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9430a9a6d93a353f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9430a9a6d93a353f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9430a9a6d93a353f)]
    #[bench::space_run(args = (8usize), setup = setup_native_9430a9a6d93a353f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9430a9a6d93a353f)]
    #[bench::alternating(args = (10usize), setup = setup_native_9430a9a6d93a353f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9430a9a6d93a353f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9430a9a6d93a353f)]
    fn native_9430a9a6d93a353f(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9430a9a6d93a353f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9430a9a6d93a353f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9430A9A6D93A353F,
        GROUP_NAME,
        "count_rust_i_b_in_0_9430a9a6d93a353f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9430a9a6d93a353f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9430a9a6d93a353f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9430a9a6d93a353f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9430a9a6d93a353f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9430a9a6d93a353f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9430a9a6d93a353f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9430a9a6d93a353f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9430a9a6d93a353f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9430a9a6d93a353f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9430a9a6d93a353f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9430a9a6d93a353f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9430a9a6d93a353f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9430a9a6d93a353f)]
    fn rust_9430a9a6d93a353f(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9430a9a6d93a353f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9430a9a6d93a353f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9430A9A6D93A353F,
        GROUP_NAME,
        "count_rust_i_b_in_0_9430a9a6d93a353f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9430a9a6d93a353f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9430a9a6d93a353f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9430a9a6d93a353f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9430a9a6d93a353f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9430a9a6d93a353f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9430a9a6d93a353f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9430a9a6d93a353f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9430a9a6d93a353f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9430a9a6d93a353f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9430a9a6d93a353f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9430a9a6d93a353f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9430a9a6d93a353f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9430a9a6d93a353f)]
    fn reference_9430a9a6d93a353f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9430a9a6d93a353f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_15fc1033ae4100bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_15FC1033AE4100BB,
        GROUP_NAME,
        "count_pcre_a_z0_9_15fc1033ae4100bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_15fc1033ae4100bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_15fc1033ae4100bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_15fc1033ae4100bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_15fc1033ae4100bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_15fc1033ae4100bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_15fc1033ae4100bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_15fc1033ae4100bb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_15fc1033ae4100bb)]
    #[bench::space_run(args = (8usize), setup = setup_native_15fc1033ae4100bb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_15fc1033ae4100bb)]
    #[bench::alternating(args = (10usize), setup = setup_native_15fc1033ae4100bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_15fc1033ae4100bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_15fc1033ae4100bb)]
    fn native_15fc1033ae4100bb(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_15fc1033ae4100bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_15fc1033ae4100bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_15FC1033AE4100BB,
        GROUP_NAME,
        "count_rust_a_z0_9_15fc1033ae4100bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_15fc1033ae4100bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_15fc1033ae4100bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_15fc1033ae4100bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_15fc1033ae4100bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_15fc1033ae4100bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_15fc1033ae4100bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_15fc1033ae4100bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_15fc1033ae4100bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_15fc1033ae4100bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_15fc1033ae4100bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_15fc1033ae4100bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_15fc1033ae4100bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_15fc1033ae4100bb)]
    fn rust_15fc1033ae4100bb(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_15fc1033ae4100bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15fc1033ae4100bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15FC1033AE4100BB,
        GROUP_NAME,
        "count_rust_a_z0_9_15fc1033ae4100bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15fc1033ae4100bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15fc1033ae4100bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15fc1033ae4100bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15fc1033ae4100bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15fc1033ae4100bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15fc1033ae4100bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15fc1033ae4100bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15fc1033ae4100bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15fc1033ae4100bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15fc1033ae4100bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15fc1033ae4100bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15fc1033ae4100bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15fc1033ae4100bb)]
    fn reference_15fc1033ae4100bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15fc1033ae4100bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4ca9a8473d0da429(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4CA9A8473D0DA429,
        GROUP_NAME,
        "count_rust_a_z0_9_z_4ca9a8473d0da429"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4ca9a8473d0da429)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4ca9a8473d0da429)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4ca9a8473d0da429)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4ca9a8473d0da429)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4ca9a8473d0da429)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4ca9a8473d0da429)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4ca9a8473d0da429)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4ca9a8473d0da429)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4ca9a8473d0da429)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4ca9a8473d0da429)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4ca9a8473d0da429)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4ca9a8473d0da429)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4ca9a8473d0da429)]
    fn rust_4ca9a8473d0da429(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4ca9a8473d0da429"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4ca9a8473d0da429(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4CA9A8473D0DA429,
        GROUP_NAME,
        "count_rust_a_z0_9_z_4ca9a8473d0da429"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4ca9a8473d0da429)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4ca9a8473d0da429)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4ca9a8473d0da429)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4ca9a8473d0da429)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4ca9a8473d0da429)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4ca9a8473d0da429)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4ca9a8473d0da429)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4ca9a8473d0da429)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4ca9a8473d0da429)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4ca9a8473d0da429)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4ca9a8473d0da429)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4ca9a8473d0da429)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4ca9a8473d0da429)]
    fn reference_4ca9a8473d0da429(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4ca9a8473d0da429"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c26384fcb11964ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C26384FCB11964CA,
        GROUP_NAME,
        "count_rust_js_es6_z_c26384fcb11964ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c26384fcb11964ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c26384fcb11964ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c26384fcb11964ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c26384fcb11964ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c26384fcb11964ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c26384fcb11964ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c26384fcb11964ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c26384fcb11964ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c26384fcb11964ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c26384fcb11964ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c26384fcb11964ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c26384fcb11964ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c26384fcb11964ca)]
    fn rust_c26384fcb11964ca(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c26384fcb11964ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c26384fcb11964ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C26384FCB11964CA,
        GROUP_NAME,
        "count_rust_js_es6_z_c26384fcb11964ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c26384fcb11964ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c26384fcb11964ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c26384fcb11964ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c26384fcb11964ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c26384fcb11964ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c26384fcb11964ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c26384fcb11964ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c26384fcb11964ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c26384fcb11964ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c26384fcb11964ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c26384fcb11964ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c26384fcb11964ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c26384fcb11964ca)]
    fn reference_c26384fcb11964ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c26384fcb11964ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_045159039c091a59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_045159039C091A59,
        GROUP_NAME,
        "count_rust_kfthwa_build_b_045159039c091a59"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_045159039c091a59)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_045159039c091a59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_045159039c091a59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_045159039c091a59)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_045159039c091a59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_045159039c091a59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_045159039c091a59)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_045159039c091a59)]
    #[bench::space_run(args = (8usize), setup = setup_rust_045159039c091a59)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_045159039c091a59)]
    #[bench::alternating(args = (10usize), setup = setup_rust_045159039c091a59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_045159039c091a59)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_045159039c091a59)]
    fn rust_045159039c091a59(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_045159039c091a59"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_045159039c091a59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_045159039C091A59,
        GROUP_NAME,
        "count_rust_kfthwa_build_b_045159039c091a59"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_045159039c091a59)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_045159039c091a59)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_045159039c091a59)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_045159039c091a59)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_045159039c091a59)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_045159039c091a59)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_045159039c091a59)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_045159039c091a59)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_045159039c091a59)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_045159039c091a59)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_045159039c091a59)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_045159039c091a59)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_045159039c091a59)]
    fn reference_045159039c091a59(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_045159039c091a59"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2b7b4841b0a0d8dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2B7B4841B0A0D8DD,
        GROUP_NAME,
        "count_rust_kindle_build_b_2b7b4841b0a0d8dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2b7b4841b0a0d8dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2b7b4841b0a0d8dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2b7b4841b0a0d8dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2b7b4841b0a0d8dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2b7b4841b0a0d8dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2b7b4841b0a0d8dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2b7b4841b0a0d8dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2b7b4841b0a0d8dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2b7b4841b0a0d8dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2b7b4841b0a0d8dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2b7b4841b0a0d8dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2b7b4841b0a0d8dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2b7b4841b0a0d8dd)]
    fn rust_2b7b4841b0a0d8dd(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2b7b4841b0a0d8dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2b7b4841b0a0d8dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2B7B4841B0A0D8DD,
        GROUP_NAME,
        "count_rust_kindle_build_b_2b7b4841b0a0d8dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2b7b4841b0a0d8dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2b7b4841b0a0d8dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2b7b4841b0a0d8dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2b7b4841b0a0d8dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2b7b4841b0a0d8dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2b7b4841b0a0d8dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2b7b4841b0a0d8dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2b7b4841b0a0d8dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2b7b4841b0a0d8dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2b7b4841b0a0d8dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2b7b4841b0a0d8dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2b7b4841b0a0d8dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2b7b4841b0a0d8dd)]
    fn reference_2b7b4841b0a0d8dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2b7b4841b0a0d8dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_53ae824ec28b58b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_53AE824EC28B58B1,
        GROUP_NAME,
        "count_rust_kfthwi_build_b_53ae824ec28b58b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_53ae824ec28b58b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_53ae824ec28b58b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_53ae824ec28b58b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_53ae824ec28b58b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_53ae824ec28b58b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_53ae824ec28b58b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_53ae824ec28b58b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_53ae824ec28b58b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_53ae824ec28b58b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_53ae824ec28b58b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_53ae824ec28b58b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_53ae824ec28b58b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_53ae824ec28b58b1)]
    fn rust_53ae824ec28b58b1(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_53ae824ec28b58b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_53ae824ec28b58b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_53AE824EC28B58B1,
        GROUP_NAME,
        "count_rust_kfthwi_build_b_53ae824ec28b58b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_53ae824ec28b58b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_53ae824ec28b58b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_53ae824ec28b58b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_53ae824ec28b58b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_53ae824ec28b58b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_53ae824ec28b58b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_53ae824ec28b58b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_53ae824ec28b58b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_53ae824ec28b58b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_53ae824ec28b58b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_53ae824ec28b58b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_53ae824ec28b58b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_53ae824ec28b58b1)]
    fn reference_53ae824ec28b58b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_53ae824ec28b58b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_74bb213868eea0eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_74BB213868EEA0EB,
        GROUP_NAME,
        "count_rust_kfjwi_build_b_74bb213868eea0eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_74bb213868eea0eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_74bb213868eea0eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_74bb213868eea0eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_74bb213868eea0eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_74bb213868eea0eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_74bb213868eea0eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_74bb213868eea0eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_74bb213868eea0eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_74bb213868eea0eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_74bb213868eea0eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_74bb213868eea0eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_74bb213868eea0eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_74bb213868eea0eb)]
    fn rust_74bb213868eea0eb(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_74bb213868eea0eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_74bb213868eea0eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_74BB213868EEA0EB,
        GROUP_NAME,
        "count_rust_kfjwi_build_b_74bb213868eea0eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_74bb213868eea0eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_74bb213868eea0eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_74bb213868eea0eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_74bb213868eea0eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_74bb213868eea0eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_74bb213868eea0eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_74bb213868eea0eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_74bb213868eea0eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_74bb213868eea0eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_74bb213868eea0eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_74bb213868eea0eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_74bb213868eea0eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_74bb213868eea0eb)]
    fn reference_74bb213868eea0eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_74bb213868eea0eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e1b1816e5e42422(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9E1B1816E5E42422,
        GROUP_NAME,
        "count_rust_kfapwa_build_b_9e1b1816e5e42422"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9e1b1816e5e42422)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e1b1816e5e42422)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e1b1816e5e42422)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e1b1816e5e42422)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e1b1816e5e42422)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e1b1816e5e42422)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e1b1816e5e42422)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e1b1816e5e42422)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e1b1816e5e42422)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e1b1816e5e42422)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e1b1816e5e42422)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e1b1816e5e42422)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e1b1816e5e42422)]
    fn rust_9e1b1816e5e42422(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e1b1816e5e42422"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e1b1816e5e42422(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E1B1816E5E42422,
        GROUP_NAME,
        "count_rust_kfapwa_build_b_9e1b1816e5e42422"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e1b1816e5e42422)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e1b1816e5e42422)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e1b1816e5e42422)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e1b1816e5e42422)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e1b1816e5e42422)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e1b1816e5e42422)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e1b1816e5e42422)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e1b1816e5e42422)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e1b1816e5e42422)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e1b1816e5e42422)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e1b1816e5e42422)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e1b1816e5e42422)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e1b1816e5e42422)]
    fn reference_9e1b1816e5e42422(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e1b1816e5e42422"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e9fc60b95158faa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9E9FC60B95158FAA,
        GROUP_NAME,
        "count_rust_kfapwi_build_b_9e9fc60b95158faa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9e9fc60b95158faa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e9fc60b95158faa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e9fc60b95158faa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e9fc60b95158faa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e9fc60b95158faa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e9fc60b95158faa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e9fc60b95158faa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e9fc60b95158faa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e9fc60b95158faa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e9fc60b95158faa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e9fc60b95158faa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e9fc60b95158faa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e9fc60b95158faa)]
    fn rust_9e9fc60b95158faa(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e9fc60b95158faa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e9fc60b95158faa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E9FC60B95158FAA,
        GROUP_NAME,
        "count_rust_kfapwi_build_b_9e9fc60b95158faa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e9fc60b95158faa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e9fc60b95158faa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e9fc60b95158faa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e9fc60b95158faa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e9fc60b95158faa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e9fc60b95158faa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e9fc60b95158faa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e9fc60b95158faa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e9fc60b95158faa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e9fc60b95158faa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e9fc60b95158faa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e9fc60b95158faa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e9fc60b95158faa)]
    fn reference_9e9fc60b95158faa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e9fc60b95158faa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a037d1cc20b695a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A037D1CC20B695A1,
        GROUP_NAME,
        "count_rust_kftt_build_b_a037d1cc20b695a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a037d1cc20b695a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a037d1cc20b695a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a037d1cc20b695a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a037d1cc20b695a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a037d1cc20b695a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a037d1cc20b695a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a037d1cc20b695a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a037d1cc20b695a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a037d1cc20b695a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a037d1cc20b695a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a037d1cc20b695a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a037d1cc20b695a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a037d1cc20b695a1)]
    fn rust_a037d1cc20b695a1(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a037d1cc20b695a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a037d1cc20b695a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A037D1CC20B695A1,
        GROUP_NAME,
        "count_rust_kftt_build_b_a037d1cc20b695a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a037d1cc20b695a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a037d1cc20b695a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a037d1cc20b695a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a037d1cc20b695a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a037d1cc20b695a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a037d1cc20b695a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a037d1cc20b695a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a037d1cc20b695a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a037d1cc20b695a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a037d1cc20b695a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a037d1cc20b695a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a037d1cc20b695a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a037d1cc20b695a1)]
    fn reference_a037d1cc20b695a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a037d1cc20b695a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dba850db06ee9de3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DBA850DB06EE9DE3,
        GROUP_NAME,
        "count_rust_kfjwa_build_b_dba850db06ee9de3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dba850db06ee9de3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dba850db06ee9de3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dba850db06ee9de3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dba850db06ee9de3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dba850db06ee9de3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dba850db06ee9de3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dba850db06ee9de3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dba850db06ee9de3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dba850db06ee9de3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dba850db06ee9de3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dba850db06ee9de3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dba850db06ee9de3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dba850db06ee9de3)]
    fn rust_dba850db06ee9de3(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dba850db06ee9de3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dba850db06ee9de3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DBA850DB06EE9DE3,
        GROUP_NAME,
        "count_rust_kfjwa_build_b_dba850db06ee9de3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dba850db06ee9de3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dba850db06ee9de3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dba850db06ee9de3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dba850db06ee9de3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dba850db06ee9de3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dba850db06ee9de3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dba850db06ee9de3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dba850db06ee9de3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dba850db06ee9de3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dba850db06ee9de3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dba850db06ee9de3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dba850db06ee9de3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dba850db06ee9de3)]
    fn reference_dba850db06ee9de3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dba850db06ee9de3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7975b75ba0ecc1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7975B75BA0ECC1F,
        GROUP_NAME,
        "count_rust_kfsowi_build_b_f7975b75ba0ecc1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7975b75ba0ecc1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7975b75ba0ecc1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7975b75ba0ecc1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7975b75ba0ecc1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7975b75ba0ecc1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7975b75ba0ecc1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7975b75ba0ecc1f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7975b75ba0ecc1f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7975b75ba0ecc1f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7975b75ba0ecc1f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7975b75ba0ecc1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7975b75ba0ecc1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7975b75ba0ecc1f)]
    fn rust_f7975b75ba0ecc1f(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7975b75ba0ecc1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7975b75ba0ecc1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7975B75BA0ECC1F,
        GROUP_NAME,
        "count_rust_kfsowi_build_b_f7975b75ba0ecc1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7975b75ba0ecc1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7975b75ba0ecc1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7975b75ba0ecc1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7975b75ba0ecc1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7975b75ba0ecc1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7975b75ba0ecc1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7975b75ba0ecc1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7975b75ba0ecc1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7975b75ba0ecc1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7975b75ba0ecc1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7975b75ba0ecc1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7975b75ba0ecc1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7975b75ba0ecc1f)]
    fn reference_f7975b75ba0ecc1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7975b75ba0ecc1f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2a4d160910deabbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2A4D160910DEABBC,
        GROUP_NAME,
        "count_pcre_releases_latest_2a4d160910deabbc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2a4d160910deabbc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2a4d160910deabbc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2a4d160910deabbc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2a4d160910deabbc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2a4d160910deabbc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2a4d160910deabbc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2a4d160910deabbc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2a4d160910deabbc)]
    #[bench::space_run(args = (8usize), setup = setup_native_2a4d160910deabbc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2a4d160910deabbc)]
    #[bench::alternating(args = (10usize), setup = setup_native_2a4d160910deabbc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2a4d160910deabbc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2a4d160910deabbc)]
    fn native_2a4d160910deabbc(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2a4d160910deabbc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a4d160910deabbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2A4D160910DEABBC,
        GROUP_NAME,
        "count_rust_releases_latest_2a4d160910deabbc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2a4d160910deabbc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a4d160910deabbc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a4d160910deabbc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a4d160910deabbc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a4d160910deabbc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a4d160910deabbc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a4d160910deabbc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a4d160910deabbc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a4d160910deabbc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a4d160910deabbc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a4d160910deabbc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a4d160910deabbc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a4d160910deabbc)]
    fn rust_2a4d160910deabbc(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a4d160910deabbc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a4d160910deabbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A4D160910DEABBC,
        GROUP_NAME,
        "count_rust_releases_latest_2a4d160910deabbc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a4d160910deabbc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a4d160910deabbc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a4d160910deabbc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a4d160910deabbc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a4d160910deabbc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a4d160910deabbc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a4d160910deabbc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a4d160910deabbc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a4d160910deabbc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a4d160910deabbc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a4d160910deabbc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a4d160910deabbc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a4d160910deabbc)]
    fn reference_2a4d160910deabbc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a4d160910deabbc"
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
                criterion::BenchmarkId::new(NATIVE_40725CB9E2634839.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_40725cb9e2634839(regime);
                    bencher.iter(|| native_40725cb9e2634839(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40725CB9E2634839.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40725cb9e2634839(regime);
                    bencher.iter(|| rust_40725cb9e2634839(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40725CB9E2634839.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40725cb9e2634839(regime);
                    bencher.iter(|| reference_40725cb9e2634839(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_09E314EACF77271F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09e314eacf77271f(regime);
                    bencher.iter(|| native_09e314eacf77271f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09E314EACF77271F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09e314eacf77271f(regime);
                    bencher.iter(|| rust_09e314eacf77271f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09E314EACF77271F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09e314eacf77271f(regime);
                    bencher.iter(|| reference_09e314eacf77271f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CD5A2D8CBC9029D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cd5a2d8cbc9029d2(regime);
                    bencher.iter(|| native_cd5a2d8cbc9029d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD5A2D8CBC9029D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd5a2d8cbc9029d2(regime);
                    bencher.iter(|| rust_cd5a2d8cbc9029d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD5A2D8CBC9029D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd5a2d8cbc9029d2(regime);
                    bencher.iter(|| reference_cd5a2d8cbc9029d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_03486EEC06B1A7D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_03486eec06b1a7d9(regime);
                    bencher.iter(|| native_03486eec06b1a7d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_03486EEC06B1A7D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03486eec06b1a7d9(regime);
                    bencher.iter(|| rust_03486eec06b1a7d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03486EEC06B1A7D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03486eec06b1a7d9(regime);
                    bencher.iter(|| reference_03486eec06b1a7d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_24E1A71C69CDC8AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_24e1a71c69cdc8ab(regime);
                    bencher.iter(|| native_24e1a71c69cdc8ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_24E1A71C69CDC8AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_24e1a71c69cdc8ab(regime);
                    bencher.iter(|| rust_24e1a71c69cdc8ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_24E1A71C69CDC8AB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_24e1a71c69cdc8ab(regime);
                    bencher.iter(|| reference_24e1a71c69cdc8ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_956839A61E6D1819.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_956839a61e6d1819(regime);
                    bencher.iter(|| native_956839a61e6d1819(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_956839A61E6D1819.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_956839a61e6d1819(regime);
                    bencher.iter(|| rust_956839a61e6d1819(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_956839A61E6D1819.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_956839a61e6d1819(regime);
                    bencher.iter(|| reference_956839a61e6d1819(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FE5E16C5BABFD175.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fe5e16c5babfd175(regime);
                    bencher.iter(|| native_fe5e16c5babfd175(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE5E16C5BABFD175.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe5e16c5babfd175(regime);
                    bencher.iter(|| rust_fe5e16c5babfd175(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE5E16C5BABFD175.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe5e16c5babfd175(regime);
                    bencher.iter(|| reference_fe5e16c5babfd175(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_774D31A0B1DEBC35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_774d31a0b1debc35(regime);
                    bencher.iter(|| rust_774d31a0b1debc35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_774D31A0B1DEBC35.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_774d31a0b1debc35(regime);
                    bencher.iter(|| reference_774d31a0b1debc35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9430A9A6D93A353F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9430a9a6d93a353f(regime);
                    bencher.iter(|| native_9430a9a6d93a353f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9430A9A6D93A353F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9430a9a6d93a353f(regime);
                    bencher.iter(|| rust_9430a9a6d93a353f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9430A9A6D93A353F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9430a9a6d93a353f(regime);
                    bencher.iter(|| reference_9430a9a6d93a353f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_15FC1033AE4100BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_15fc1033ae4100bb(regime);
                    bencher.iter(|| native_15fc1033ae4100bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_15FC1033AE4100BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_15fc1033ae4100bb(regime);
                    bencher.iter(|| rust_15fc1033ae4100bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15FC1033AE4100BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15fc1033ae4100bb(regime);
                    bencher.iter(|| reference_15fc1033ae4100bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4CA9A8473D0DA429.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4ca9a8473d0da429(regime);
                    bencher.iter(|| rust_4ca9a8473d0da429(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4CA9A8473D0DA429.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4ca9a8473d0da429(regime);
                    bencher.iter(|| reference_4ca9a8473d0da429(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C26384FCB11964CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c26384fcb11964ca(regime);
                    bencher.iter(|| rust_c26384fcb11964ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C26384FCB11964CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c26384fcb11964ca(regime);
                    bencher.iter(|| reference_c26384fcb11964ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_045159039C091A59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_045159039c091a59(regime);
                    bencher.iter(|| rust_045159039c091a59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_045159039C091A59.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_045159039c091a59(regime);
                    bencher.iter(|| reference_045159039c091a59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2B7B4841B0A0D8DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2b7b4841b0a0d8dd(regime);
                    bencher.iter(|| rust_2b7b4841b0a0d8dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2B7B4841B0A0D8DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2b7b4841b0a0d8dd(regime);
                    bencher.iter(|| reference_2b7b4841b0a0d8dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_53AE824EC28B58B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_53ae824ec28b58b1(regime);
                    bencher.iter(|| rust_53ae824ec28b58b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_53AE824EC28B58B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_53ae824ec28b58b1(regime);
                    bencher.iter(|| reference_53ae824ec28b58b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_74BB213868EEA0EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_74bb213868eea0eb(regime);
                    bencher.iter(|| rust_74bb213868eea0eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_74BB213868EEA0EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_74bb213868eea0eb(regime);
                    bencher.iter(|| reference_74bb213868eea0eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E1B1816E5E42422.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e1b1816e5e42422(regime);
                    bencher.iter(|| rust_9e1b1816e5e42422(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E1B1816E5E42422.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e1b1816e5e42422(regime);
                    bencher.iter(|| reference_9e1b1816e5e42422(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E9FC60B95158FAA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e9fc60b95158faa(regime);
                    bencher.iter(|| rust_9e9fc60b95158faa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E9FC60B95158FAA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e9fc60b95158faa(regime);
                    bencher.iter(|| reference_9e9fc60b95158faa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A037D1CC20B695A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a037d1cc20b695a1(regime);
                    bencher.iter(|| rust_a037d1cc20b695a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A037D1CC20B695A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a037d1cc20b695a1(regime);
                    bencher.iter(|| reference_a037d1cc20b695a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DBA850DB06EE9DE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dba850db06ee9de3(regime);
                    bencher.iter(|| rust_dba850db06ee9de3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DBA850DB06EE9DE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dba850db06ee9de3(regime);
                    bencher.iter(|| reference_dba850db06ee9de3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7975B75BA0ECC1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7975b75ba0ecc1f(regime);
                    bencher.iter(|| rust_f7975b75ba0ecc1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7975B75BA0ECC1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7975b75ba0ecc1f(regime);
                    bencher.iter(|| reference_f7975b75ba0ecc1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2A4D160910DEABBC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2a4d160910deabbc(regime);
                    bencher.iter(|| native_2a4d160910deabbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A4D160910DEABBC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a4d160910deabbc(regime);
                    bencher.iter(|| rust_2a4d160910deabbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A4D160910DEABBC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a4d160910deabbc(regime);
                    bencher.iter(|| reference_2a4d160910deabbc(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_40725CB9E2634839 , RUST_40725CB9E2634839 , REFERENCE_40725CB9E2634839 , NATIVE_09E314EACF77271F , RUST_09E314EACF77271F , REFERENCE_09E314EACF77271F , NATIVE_CD5A2D8CBC9029D2 , RUST_CD5A2D8CBC9029D2 , REFERENCE_CD5A2D8CBC9029D2 , NATIVE_03486EEC06B1A7D9 , RUST_03486EEC06B1A7D9 , REFERENCE_03486EEC06B1A7D9 , NATIVE_24E1A71C69CDC8AB , RUST_24E1A71C69CDC8AB , REFERENCE_24E1A71C69CDC8AB , NATIVE_956839A61E6D1819 , RUST_956839A61E6D1819 , REFERENCE_956839A61E6D1819 , NATIVE_FE5E16C5BABFD175 , RUST_FE5E16C5BABFD175 , REFERENCE_FE5E16C5BABFD175 , RUST_774D31A0B1DEBC35 , REFERENCE_774D31A0B1DEBC35 , NATIVE_9430A9A6D93A353F , RUST_9430A9A6D93A353F , REFERENCE_9430A9A6D93A353F , NATIVE_15FC1033AE4100BB , RUST_15FC1033AE4100BB , REFERENCE_15FC1033AE4100BB , RUST_4CA9A8473D0DA429 , REFERENCE_4CA9A8473D0DA429 , RUST_C26384FCB11964CA , REFERENCE_C26384FCB11964CA , RUST_045159039C091A59 , REFERENCE_045159039C091A59 , RUST_2B7B4841B0A0D8DD , REFERENCE_2B7B4841B0A0D8DD , RUST_53AE824EC28B58B1 , REFERENCE_53AE824EC28B58B1 , RUST_74BB213868EEA0EB , REFERENCE_74BB213868EEA0EB , RUST_9E1B1816E5E42422 , REFERENCE_9E1B1816E5E42422 , RUST_9E9FC60B95158FAA , REFERENCE_9E9FC60B95158FAA , RUST_A037D1CC20B695A1 , REFERENCE_A037D1CC20B695A1 , RUST_DBA850DB06EE9DE3 , REFERENCE_DBA850DB06EE9DE3 , RUST_F7975B75BA0ECC1F , REFERENCE_F7975B75BA0ECC1F , NATIVE_2A4D160910DEABBC , RUST_2A4D160910DEABBC , REFERENCE_2A4D160910DEABBC] , } , } ,);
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
