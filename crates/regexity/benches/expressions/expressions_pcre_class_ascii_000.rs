//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_class_ascii_000";
regexity::regex!(Native0, "([A-Z][a-z])", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "([A-Z][a-z])", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "([Dd]ebian)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "([Dd]ebian)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(Black[Bb]erry)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(Black[Bb]erry)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(Play[Bb]ook)", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(Play[Bb]ook)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "([ \\%~\\^:\\?\\*\\[\\t\\\\])", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "([ \\%~\\^:\\?\\*\\[\\t\\\\])", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "([()%!^\"<>&|])", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "([()%!^\"<>&|])", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "([\\\"\\\\\\$\\@])", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "([\\\"\\\\\\$\\@])", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "([.*+?^${}()|\\[\\]\\\\])", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "([.*+?^${}()|\\[\\]\\\\])", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(\\+|\\-|\\*|\\\\|=|:|#)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(\\+|\\-|\\*|\\\\|=|:|#)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "([\\x00-\\x08\\x0b\\x0e-\\x1f])", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "([\\x00-\\x08\\x0b\\x0e-\\x1f])", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "([\\x00-\\x1f])", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "([\\x00-\\x1f])", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "([\\\\\\'\\\"\\/])", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "([\\\\\\'\\\"\\/])", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "([\\/\"%;\\t\\\\])", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "([\\/\"%;\\t\\\\])", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "([[:cntrl:]])", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "([[:cntrl:]])", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "([a-zd])([A-Z])", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "([a-zd])([A-Z])", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "([a-zA-Z0-9_])(?:\\.)([a-zA-Z0-9_])",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "([a-zA-Z0-9_])(?:\\.)([a-zA-Z0-9_])",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(Trident)/(7|8)\\.(0)", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(Trident)/(7|8)\\.(0)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(CFNetwork)/6(7)2\\.(0)\\.(?:2|8)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(CFNetwork)/6(7)2\\.(0)\\.(?:2|8)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "[.-]([[:alpha:]])", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "[.-]([[:alpha:]])", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "[&?]date=previous1", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "[&?]date=previous1", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "[&?]date=last1", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "[&?]date=last1", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "[&?]period=range", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "[&?]period=range", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "[\\x0a\\x0d]HotKey=[1-9]", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "[\\x0a\\x0d]HotKey=[1-9]", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "[Cc]hr\\([Ss]tr\\(", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "[Cc]hr\\([Ss]tr\\(", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "%([89a-fA-F][0-9a-fA-F])", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "%([89a-fA-F][0-9a-fA-F])", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "---([a-fA-F0-9][a-fA-F0-9])---", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "---([a-fA-F0-9][a-fA-F0-9])---", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\.patch([\"?])", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\.patch([\"?])", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "-([a-z0-9_])", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "-([a-z0-9_])", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\.diff([\"?])", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\.diff([\"?])", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\/GoTo(E|R)", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\/GoTo(E|R)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\\\([\\\\$quote])", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\\\([\\\\$quote])", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "QuotedId=(0|1)", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "QuotedId=(0|1)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2368usize,
        id: "2879a09d713ee1aa",
        pattern: "([A-Z][a-z])",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Tools.php",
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
        index: 2381usize,
        id: "609242d87866f6ab",
        pattern: "([Dd]ebian)",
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
        index: 1848usize,
        id: "4e018176d917a99b",
        pattern: "(Black[Bb]erry)",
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
        index: 2098usize,
        id: "543004b6c23bffc7",
        pattern: "(Play[Bb]ook)",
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
        index: 2272usize,
        id: "075d0aa86c2aafa9",
        pattern: "([ \\%~\\^:\\?\\*\\[\\t\\\\])",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/Git/SVN.pm",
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
        index: 2288usize,
        id: "28056195db3b5f3f",
        pattern: "([()%!^\"<>&|])",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/Win32/ShellQuote.pm",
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
        index: 2391usize,
        id: "30c691a4500be4a4",
        pattern: "([\\\"\\\\\\$\\@])",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/lib/dumpvar.pl",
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
        index: 2311usize,
        id: "349145cf875ccb71",
        pattern: "([.*+?^${}()|\\[\\]\\\\])",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/app/services/word_watcher.rb",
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
        index: 2609usize,
        id: "4211f59731358a02",
        pattern: "(\\+|\\-|\\*|\\\\|=|:|#)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/mvextensions/mvbasic/blob/eabc68942a32b6420b832145f2defdff4ed6dff9/Syntaxes/QM.tmLanguage.json",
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
        index: 2452usize,
        id: "4fec03f10e2a0644",
        pattern: "([\\x00-\\x08\\x0b\\x0e-\\x1f])",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/JSON/PP.pm",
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
        index: 2453usize,
        id: "8e76a4247a160bd2",
        pattern: "([\\x00-\\x1f])",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/Meta/YAML.pm",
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
        index: 2406usize,
        id: "a3c73431e335ec10",
        pattern: "([\\\\\\'\\\"\\/])",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/Template.pm",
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
        index: 2398usize,
        id: "bcb4c1770322c02f",
        pattern: "([\\/\"%;\\t\\\\])",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SeqIO/ace.pm",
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
        index: 2385usize,
        id: "e293d56ae3585a29",
        pattern: "([[:cntrl:]])",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/gitweb/gitweb.perl",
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
        index: 2575usize,
        id: "150183680f1d24e3",
        pattern: "([a-zd])([A-Z])",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Inflector.php",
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
        index: 2550usize,
        id: "7e21760a19c498f3",
        pattern: "([a-zA-Z0-9_])(?:\\.)([a-zA-Z0-9_])",
        engine: "Oniguruma",
        url: "https://github.com/simnalamburt/rust-pragmatic-segmenter/blob/2cb44568026a143895c3c8fca2aabfb46ee8c64c/src/lib.rs#L137",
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
        index: 2201usize,
        id: "c4ec612184869914",
        pattern: "(Trident)/(7|8)\\.(0)",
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
        index: 1875usize,
        id: "d9105cc7ba1db249",
        pattern: "(CFNetwork)/6(7)2\\.(0)\\.(?:2|8)",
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
        index: 5457usize,
        id: "93bcd55452298e6d",
        pattern: "[.-]([[:alpha:]])",
        engine: "Ruby Onigmo",
        url: "https://github.com/elastic/logstash/blob/dd88bfb8cc09443833c68c9bb59a8e420b00489c/rakelib/artifacts.rake",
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
        index: 5366usize,
        id: "14de93806523db81",
        pattern: "[&?]date=previous1",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Archiver/Request.php",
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
        index: 5365usize,
        id: "8396deb6dd30aab2",
        pattern: "[&?]date=last1",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Archiver/Request.php",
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
        index: 5367usize,
        id: "d90543e301f30715",
        pattern: "[&?]period=range",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Archiver/Request.php",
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
        index: 5828usize,
        id: "16e0451309b8931a",
        pattern: "[\\x0a\\x0d]HotKey=[1-9]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_url_persitence.yar",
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
        index: 5603usize,
        id: "4108b00bc591e571",
        pattern: "[Cc]hr\\([Ss]tr\\(",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 361usize,
        id: "398cf8d2e630df9e",
        pattern: "%([89a-fA-F][0-9a-fA-F])",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/URI.pm",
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
        index: 3328usize,
        id: "a841d87c715f5c0a",
        pattern: "---([a-fA-F0-9][a-fA-F0-9])---",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 6760usize,
        id: "11dfdede67a0c767",
        pattern: "\\.patch([\"?])",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/patches.rb",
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
        index: 3298usize,
        id: "2e3e3019a61cae66",
        pattern: "-([a-z0-9_])",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/base/Module.php",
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
        index: 6725usize,
        id: "3f0f87ebbdca33f8",
        pattern: "\\.diff([\"?])",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/patches.rb",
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
        index: 6827usize,
        id: "5c6a7f2b629d3aa1",
        pattern: "\\/GoTo(E|R)",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/maldocs/Maldoc_PDF.yar",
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
        index: 7485usize,
        id: "9a16fe535f30f1ee",
        pattern: "\\\\([\\\\$quote])",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/Interface/REST.pm",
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
        index: 5101usize,
        id: "b069251d4ea2c777",
        pattern: "QuotedId=(0|1)",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/database/drivers/pdo/subdrivers/pdo_sqlsrv_driver.php",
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
    fn setup_rust_2879a09d713ee1aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2879A09D713EE1AA,
        GROUP_NAME,
        "count_rust_a_z_a_z_2879a09d713ee1aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2879a09d713ee1aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2879a09d713ee1aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2879a09d713ee1aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2879a09d713ee1aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2879a09d713ee1aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2879a09d713ee1aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2879a09d713ee1aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2879a09d713ee1aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2879a09d713ee1aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2879a09d713ee1aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2879a09d713ee1aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2879a09d713ee1aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2879a09d713ee1aa)]
    fn rust_2879a09d713ee1aa(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2879a09d713ee1aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2879a09d713ee1aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2879A09D713EE1AA,
        GROUP_NAME,
        "count_rust_a_z_a_z_2879a09d713ee1aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2879a09d713ee1aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2879a09d713ee1aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2879a09d713ee1aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2879a09d713ee1aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2879a09d713ee1aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2879a09d713ee1aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2879a09d713ee1aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2879a09d713ee1aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2879a09d713ee1aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2879a09d713ee1aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2879a09d713ee1aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2879a09d713ee1aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2879a09d713ee1aa)]
    fn reference_2879a09d713ee1aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2879a09d713ee1aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_609242d87866f6ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_609242D87866F6AB,
        GROUP_NAME,
        "count_rust_dd_ebian_609242d87866f6ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_609242d87866f6ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_609242d87866f6ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_609242d87866f6ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_609242d87866f6ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_609242d87866f6ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_609242d87866f6ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_609242d87866f6ab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_609242d87866f6ab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_609242d87866f6ab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_609242d87866f6ab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_609242d87866f6ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_609242d87866f6ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_609242d87866f6ab)]
    fn rust_609242d87866f6ab(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_609242d87866f6ab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_609242d87866f6ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_609242D87866F6AB,
        GROUP_NAME,
        "count_rust_dd_ebian_609242d87866f6ab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_609242d87866f6ab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_609242d87866f6ab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_609242d87866f6ab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_609242d87866f6ab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_609242d87866f6ab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_609242d87866f6ab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_609242d87866f6ab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_609242d87866f6ab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_609242d87866f6ab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_609242d87866f6ab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_609242d87866f6ab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_609242d87866f6ab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_609242d87866f6ab)]
    fn reference_609242d87866f6ab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_609242d87866f6ab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e018176d917a99b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4E018176D917A99B,
        GROUP_NAME,
        "count_rust_black_bb_erry_4e018176d917a99b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4e018176d917a99b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e018176d917a99b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e018176d917a99b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e018176d917a99b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e018176d917a99b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e018176d917a99b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e018176d917a99b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e018176d917a99b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e018176d917a99b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e018176d917a99b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e018176d917a99b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e018176d917a99b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e018176d917a99b)]
    fn rust_4e018176d917a99b(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e018176d917a99b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e018176d917a99b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E018176D917A99B,
        GROUP_NAME,
        "count_rust_black_bb_erry_4e018176d917a99b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e018176d917a99b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e018176d917a99b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e018176d917a99b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e018176d917a99b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e018176d917a99b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e018176d917a99b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e018176d917a99b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e018176d917a99b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e018176d917a99b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e018176d917a99b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e018176d917a99b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e018176d917a99b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e018176d917a99b)]
    fn reference_4e018176d917a99b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e018176d917a99b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_543004b6c23bffc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_543004B6C23BFFC7,
        GROUP_NAME,
        "count_rust_play_bb_ook_543004b6c23bffc7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_543004b6c23bffc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_543004b6c23bffc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_543004b6c23bffc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_543004b6c23bffc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_543004b6c23bffc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_543004b6c23bffc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_543004b6c23bffc7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_543004b6c23bffc7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_543004b6c23bffc7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_543004b6c23bffc7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_543004b6c23bffc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_543004b6c23bffc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_543004b6c23bffc7)]
    fn rust_543004b6c23bffc7(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_543004b6c23bffc7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_543004b6c23bffc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_543004B6C23BFFC7,
        GROUP_NAME,
        "count_rust_play_bb_ook_543004b6c23bffc7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_543004b6c23bffc7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_543004b6c23bffc7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_543004b6c23bffc7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_543004b6c23bffc7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_543004b6c23bffc7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_543004b6c23bffc7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_543004b6c23bffc7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_543004b6c23bffc7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_543004b6c23bffc7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_543004b6c23bffc7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_543004b6c23bffc7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_543004b6c23bffc7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_543004b6c23bffc7)]
    fn reference_543004b6c23bffc7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_543004b6c23bffc7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_075d0aa86c2aafa9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_075D0AA86C2AAFA9, GROUP_NAME, "count_rust_t_075d0aa86c2aafa9")]
    #[bench::empty(args = (0usize), setup = setup_rust_075d0aa86c2aafa9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_075d0aa86c2aafa9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_075d0aa86c2aafa9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_075d0aa86c2aafa9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_075d0aa86c2aafa9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_075d0aa86c2aafa9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_075d0aa86c2aafa9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_075d0aa86c2aafa9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_075d0aa86c2aafa9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_075d0aa86c2aafa9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_075d0aa86c2aafa9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_075d0aa86c2aafa9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_075d0aa86c2aafa9)]
    fn rust_075d0aa86c2aafa9(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_075d0aa86c2aafa9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_075d0aa86c2aafa9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_075D0AA86C2AAFA9,
        GROUP_NAME,
        "count_rust_t_075d0aa86c2aafa9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_075d0aa86c2aafa9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_075d0aa86c2aafa9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_075d0aa86c2aafa9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_075d0aa86c2aafa9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_075d0aa86c2aafa9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_075d0aa86c2aafa9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_075d0aa86c2aafa9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_075d0aa86c2aafa9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_075d0aa86c2aafa9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_075d0aa86c2aafa9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_075d0aa86c2aafa9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_075d0aa86c2aafa9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_075d0aa86c2aafa9)]
    fn reference_075d0aa86c2aafa9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_075d0aa86c2aafa9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28056195db3b5f3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28056195DB3B5F3F,
        GROUP_NAME,
        "count_rust_pattern_28056195db3b5f3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28056195db3b5f3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28056195db3b5f3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28056195db3b5f3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28056195db3b5f3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28056195db3b5f3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28056195db3b5f3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28056195db3b5f3f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28056195db3b5f3f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28056195db3b5f3f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28056195db3b5f3f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28056195db3b5f3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28056195db3b5f3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28056195db3b5f3f)]
    fn rust_28056195db3b5f3f(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28056195db3b5f3f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28056195db3b5f3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28056195DB3B5F3F,
        GROUP_NAME,
        "count_rust_pattern_28056195db3b5f3f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28056195db3b5f3f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28056195db3b5f3f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28056195db3b5f3f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28056195db3b5f3f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28056195db3b5f3f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28056195db3b5f3f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28056195db3b5f3f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28056195db3b5f3f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28056195db3b5f3f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28056195db3b5f3f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28056195db3b5f3f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28056195db3b5f3f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28056195db3b5f3f)]
    fn reference_28056195db3b5f3f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28056195db3b5f3f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_30c691a4500be4a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_30C691A4500BE4A4,
        GROUP_NAME,
        "count_rust_pattern_30c691a4500be4a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_30c691a4500be4a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_30c691a4500be4a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_30c691a4500be4a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_30c691a4500be4a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_30c691a4500be4a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_30c691a4500be4a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_30c691a4500be4a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_30c691a4500be4a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_30c691a4500be4a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_30c691a4500be4a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_30c691a4500be4a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_30c691a4500be4a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_30c691a4500be4a4)]
    fn rust_30c691a4500be4a4(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_30c691a4500be4a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_30c691a4500be4a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_30C691A4500BE4A4,
        GROUP_NAME,
        "count_rust_pattern_30c691a4500be4a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_30c691a4500be4a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_30c691a4500be4a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_30c691a4500be4a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_30c691a4500be4a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_30c691a4500be4a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_30c691a4500be4a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_30c691a4500be4a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_30c691a4500be4a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_30c691a4500be4a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_30c691a4500be4a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_30c691a4500be4a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_30c691a4500be4a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_30c691a4500be4a4)]
    fn reference_30c691a4500be4a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_30c691a4500be4a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_349145cf875ccb71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_349145CF875CCB71,
        GROUP_NAME,
        "count_rust_pattern_349145cf875ccb71"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_349145cf875ccb71)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_349145cf875ccb71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_349145cf875ccb71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_349145cf875ccb71)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_349145cf875ccb71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_349145cf875ccb71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_349145cf875ccb71)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_349145cf875ccb71)]
    #[bench::space_run(args = (8usize), setup = setup_rust_349145cf875ccb71)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_349145cf875ccb71)]
    #[bench::alternating(args = (10usize), setup = setup_rust_349145cf875ccb71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_349145cf875ccb71)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_349145cf875ccb71)]
    fn rust_349145cf875ccb71(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_349145cf875ccb71"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_349145cf875ccb71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_349145CF875CCB71,
        GROUP_NAME,
        "count_rust_pattern_349145cf875ccb71"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_349145cf875ccb71)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_349145cf875ccb71)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_349145cf875ccb71)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_349145cf875ccb71)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_349145cf875ccb71)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_349145cf875ccb71)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_349145cf875ccb71)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_349145cf875ccb71)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_349145cf875ccb71)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_349145cf875ccb71)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_349145cf875ccb71)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_349145cf875ccb71)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_349145cf875ccb71)]
    fn reference_349145cf875ccb71(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_349145cf875ccb71"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4211f59731358a02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4211F59731358A02,
        GROUP_NAME,
        "count_rust_pattern_4211f59731358a02"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4211f59731358a02)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4211f59731358a02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4211f59731358a02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4211f59731358a02)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4211f59731358a02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4211f59731358a02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4211f59731358a02)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4211f59731358a02)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4211f59731358a02)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4211f59731358a02)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4211f59731358a02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4211f59731358a02)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4211f59731358a02)]
    fn rust_4211f59731358a02(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4211f59731358a02"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4211f59731358a02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4211F59731358A02,
        GROUP_NAME,
        "count_rust_pattern_4211f59731358a02"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4211f59731358a02)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4211f59731358a02)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4211f59731358a02)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4211f59731358a02)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4211f59731358a02)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4211f59731358a02)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4211f59731358a02)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4211f59731358a02)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4211f59731358a02)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4211f59731358a02)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4211f59731358a02)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4211f59731358a02)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4211f59731358a02)]
    fn reference_4211f59731358a02(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4211f59731358a02"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4fec03f10e2a0644(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4FEC03F10E2A0644,
        GROUP_NAME,
        "count_rust_x00_x08_x0b_x0e_4fec03f10e2a0644"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4fec03f10e2a0644)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4fec03f10e2a0644)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4fec03f10e2a0644)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4fec03f10e2a0644)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4fec03f10e2a0644)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4fec03f10e2a0644)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4fec03f10e2a0644)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4fec03f10e2a0644)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4fec03f10e2a0644)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4fec03f10e2a0644)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4fec03f10e2a0644)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4fec03f10e2a0644)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4fec03f10e2a0644)]
    fn rust_4fec03f10e2a0644(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4fec03f10e2a0644"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4fec03f10e2a0644(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FEC03F10E2A0644,
        GROUP_NAME,
        "count_rust_x00_x08_x0b_x0e_4fec03f10e2a0644"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4fec03f10e2a0644)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4fec03f10e2a0644)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4fec03f10e2a0644)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4fec03f10e2a0644)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4fec03f10e2a0644)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4fec03f10e2a0644)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4fec03f10e2a0644)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4fec03f10e2a0644)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4fec03f10e2a0644)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4fec03f10e2a0644)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4fec03f10e2a0644)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4fec03f10e2a0644)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4fec03f10e2a0644)]
    fn reference_4fec03f10e2a0644(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4fec03f10e2a0644"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e76a4247a160bd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8E76A4247A160BD2,
        GROUP_NAME,
        "count_rust_x00_x1f_8e76a4247a160bd2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8e76a4247a160bd2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e76a4247a160bd2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e76a4247a160bd2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e76a4247a160bd2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e76a4247a160bd2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e76a4247a160bd2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e76a4247a160bd2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e76a4247a160bd2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e76a4247a160bd2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e76a4247a160bd2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e76a4247a160bd2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e76a4247a160bd2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e76a4247a160bd2)]
    fn rust_8e76a4247a160bd2(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e76a4247a160bd2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e76a4247a160bd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E76A4247A160BD2,
        GROUP_NAME,
        "count_rust_x00_x1f_8e76a4247a160bd2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e76a4247a160bd2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e76a4247a160bd2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e76a4247a160bd2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e76a4247a160bd2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e76a4247a160bd2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e76a4247a160bd2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e76a4247a160bd2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e76a4247a160bd2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e76a4247a160bd2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e76a4247a160bd2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e76a4247a160bd2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e76a4247a160bd2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e76a4247a160bd2)]
    fn reference_8e76a4247a160bd2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e76a4247a160bd2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a3c73431e335ec10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A3C73431E335EC10,
        GROUP_NAME,
        "count_rust_pattern_a3c73431e335ec10"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a3c73431e335ec10)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a3c73431e335ec10)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a3c73431e335ec10)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a3c73431e335ec10)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a3c73431e335ec10)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a3c73431e335ec10)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a3c73431e335ec10)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a3c73431e335ec10)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a3c73431e335ec10)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a3c73431e335ec10)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a3c73431e335ec10)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a3c73431e335ec10)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a3c73431e335ec10)]
    fn rust_a3c73431e335ec10(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a3c73431e335ec10"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a3c73431e335ec10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A3C73431E335EC10,
        GROUP_NAME,
        "count_rust_pattern_a3c73431e335ec10"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a3c73431e335ec10)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a3c73431e335ec10)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a3c73431e335ec10)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a3c73431e335ec10)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a3c73431e335ec10)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a3c73431e335ec10)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a3c73431e335ec10)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a3c73431e335ec10)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a3c73431e335ec10)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a3c73431e335ec10)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a3c73431e335ec10)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a3c73431e335ec10)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a3c73431e335ec10)]
    fn reference_a3c73431e335ec10(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a3c73431e335ec10"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bcb4c1770322c02f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BCB4C1770322C02F, GROUP_NAME, "count_rust_t_bcb4c1770322c02f")]
    #[bench::empty(args = (0usize), setup = setup_rust_bcb4c1770322c02f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bcb4c1770322c02f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bcb4c1770322c02f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bcb4c1770322c02f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bcb4c1770322c02f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bcb4c1770322c02f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bcb4c1770322c02f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bcb4c1770322c02f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bcb4c1770322c02f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bcb4c1770322c02f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bcb4c1770322c02f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bcb4c1770322c02f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bcb4c1770322c02f)]
    fn rust_bcb4c1770322c02f(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bcb4c1770322c02f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bcb4c1770322c02f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BCB4C1770322C02F,
        GROUP_NAME,
        "count_rust_t_bcb4c1770322c02f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bcb4c1770322c02f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bcb4c1770322c02f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bcb4c1770322c02f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bcb4c1770322c02f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bcb4c1770322c02f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bcb4c1770322c02f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bcb4c1770322c02f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bcb4c1770322c02f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bcb4c1770322c02f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bcb4c1770322c02f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bcb4c1770322c02f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bcb4c1770322c02f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bcb4c1770322c02f)]
    fn reference_bcb4c1770322c02f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bcb4c1770322c02f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e293d56ae3585a29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E293D56AE3585A29, GROUP_NAME, "count_rust_cntrl_e293d56ae3585a29")]
    #[bench::empty(args = (0usize), setup = setup_rust_e293d56ae3585a29)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e293d56ae3585a29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e293d56ae3585a29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e293d56ae3585a29)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e293d56ae3585a29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e293d56ae3585a29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e293d56ae3585a29)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e293d56ae3585a29)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e293d56ae3585a29)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e293d56ae3585a29)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e293d56ae3585a29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e293d56ae3585a29)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e293d56ae3585a29)]
    fn rust_e293d56ae3585a29(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e293d56ae3585a29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e293d56ae3585a29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E293D56AE3585A29,
        GROUP_NAME,
        "count_rust_cntrl_e293d56ae3585a29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e293d56ae3585a29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e293d56ae3585a29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e293d56ae3585a29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e293d56ae3585a29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e293d56ae3585a29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e293d56ae3585a29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e293d56ae3585a29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e293d56ae3585a29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e293d56ae3585a29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e293d56ae3585a29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e293d56ae3585a29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e293d56ae3585a29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e293d56ae3585a29)]
    fn reference_e293d56ae3585a29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e293d56ae3585a29"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_150183680f1d24e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_150183680F1D24E3,
        GROUP_NAME,
        "count_rust_a_zd_a_z_150183680f1d24e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_150183680f1d24e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_150183680f1d24e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_150183680f1d24e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_150183680f1d24e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_150183680f1d24e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_150183680f1d24e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_150183680f1d24e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_150183680f1d24e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_150183680f1d24e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_150183680f1d24e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_150183680f1d24e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_150183680f1d24e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_150183680f1d24e3)]
    fn rust_150183680f1d24e3(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_150183680f1d24e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_150183680f1d24e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_150183680F1D24E3,
        GROUP_NAME,
        "count_rust_a_zd_a_z_150183680f1d24e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_150183680f1d24e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_150183680f1d24e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_150183680f1d24e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_150183680f1d24e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_150183680f1d24e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_150183680f1d24e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_150183680f1d24e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_150183680f1d24e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_150183680f1d24e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_150183680f1d24e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_150183680f1d24e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_150183680f1d24e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_150183680f1d24e3)]
    fn reference_150183680f1d24e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_150183680f1d24e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e21760a19c498f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7E21760A19C498F3,
        GROUP_NAME,
        "count_rust_a_za_z0_9_7e21760a19c498f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7e21760a19c498f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e21760a19c498f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e21760a19c498f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e21760a19c498f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e21760a19c498f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e21760a19c498f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e21760a19c498f3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e21760a19c498f3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e21760a19c498f3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e21760a19c498f3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e21760a19c498f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e21760a19c498f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e21760a19c498f3)]
    fn rust_7e21760a19c498f3(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e21760a19c498f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e21760a19c498f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E21760A19C498F3,
        GROUP_NAME,
        "count_rust_a_za_z0_9_7e21760a19c498f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e21760a19c498f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e21760a19c498f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e21760a19c498f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e21760a19c498f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e21760a19c498f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e21760a19c498f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e21760a19c498f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e21760a19c498f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e21760a19c498f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e21760a19c498f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e21760a19c498f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e21760a19c498f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e21760a19c498f3)]
    fn reference_7e21760a19c498f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e21760a19c498f3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c4ec612184869914(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C4EC612184869914,
        GROUP_NAME,
        "count_rust_trident_7_8_0_c4ec612184869914"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c4ec612184869914)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c4ec612184869914)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c4ec612184869914)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c4ec612184869914)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c4ec612184869914)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c4ec612184869914)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c4ec612184869914)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c4ec612184869914)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c4ec612184869914)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c4ec612184869914)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c4ec612184869914)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c4ec612184869914)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c4ec612184869914)]
    fn rust_c4ec612184869914(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c4ec612184869914"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c4ec612184869914(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C4EC612184869914,
        GROUP_NAME,
        "count_rust_trident_7_8_0_c4ec612184869914"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c4ec612184869914)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c4ec612184869914)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c4ec612184869914)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c4ec612184869914)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c4ec612184869914)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c4ec612184869914)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c4ec612184869914)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c4ec612184869914)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c4ec612184869914)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c4ec612184869914)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c4ec612184869914)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c4ec612184869914)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c4ec612184869914)]
    fn reference_c4ec612184869914(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c4ec612184869914"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d9105cc7ba1db249(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D9105CC7BA1DB249,
        GROUP_NAME,
        "count_rust_cfnetwork_6_7_2_d9105cc7ba1db249"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d9105cc7ba1db249)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d9105cc7ba1db249)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d9105cc7ba1db249)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d9105cc7ba1db249)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d9105cc7ba1db249)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d9105cc7ba1db249)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d9105cc7ba1db249)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d9105cc7ba1db249)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d9105cc7ba1db249)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d9105cc7ba1db249)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d9105cc7ba1db249)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d9105cc7ba1db249)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d9105cc7ba1db249)]
    fn rust_d9105cc7ba1db249(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d9105cc7ba1db249"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d9105cc7ba1db249(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D9105CC7BA1DB249,
        GROUP_NAME,
        "count_rust_cfnetwork_6_7_2_d9105cc7ba1db249"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d9105cc7ba1db249)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d9105cc7ba1db249)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d9105cc7ba1db249)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d9105cc7ba1db249)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d9105cc7ba1db249)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d9105cc7ba1db249)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d9105cc7ba1db249)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d9105cc7ba1db249)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d9105cc7ba1db249)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d9105cc7ba1db249)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d9105cc7ba1db249)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d9105cc7ba1db249)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d9105cc7ba1db249)]
    fn reference_d9105cc7ba1db249(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d9105cc7ba1db249"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_93bcd55452298e6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_93BCD55452298E6D, GROUP_NAME, "count_rust_alpha_93bcd55452298e6d")]
    #[bench::empty(args = (0usize), setup = setup_rust_93bcd55452298e6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_93bcd55452298e6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_93bcd55452298e6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_93bcd55452298e6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_93bcd55452298e6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_93bcd55452298e6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_93bcd55452298e6d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_93bcd55452298e6d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_93bcd55452298e6d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_93bcd55452298e6d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_93bcd55452298e6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_93bcd55452298e6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_93bcd55452298e6d)]
    fn rust_93bcd55452298e6d(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_93bcd55452298e6d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_93bcd55452298e6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_93BCD55452298E6D,
        GROUP_NAME,
        "count_rust_alpha_93bcd55452298e6d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_93bcd55452298e6d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_93bcd55452298e6d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_93bcd55452298e6d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_93bcd55452298e6d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_93bcd55452298e6d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_93bcd55452298e6d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_93bcd55452298e6d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_93bcd55452298e6d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_93bcd55452298e6d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_93bcd55452298e6d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_93bcd55452298e6d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_93bcd55452298e6d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_93bcd55452298e6d)]
    fn reference_93bcd55452298e6d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_93bcd55452298e6d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_14de93806523db81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_14DE93806523DB81,
        GROUP_NAME,
        "count_rust_date_previous1_14de93806523db81"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_14de93806523db81)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_14de93806523db81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_14de93806523db81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_14de93806523db81)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_14de93806523db81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_14de93806523db81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_14de93806523db81)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_14de93806523db81)]
    #[bench::space_run(args = (8usize), setup = setup_rust_14de93806523db81)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_14de93806523db81)]
    #[bench::alternating(args = (10usize), setup = setup_rust_14de93806523db81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_14de93806523db81)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_14de93806523db81)]
    fn rust_14de93806523db81(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_14de93806523db81"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_14de93806523db81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_14DE93806523DB81,
        GROUP_NAME,
        "count_rust_date_previous1_14de93806523db81"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_14de93806523db81)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_14de93806523db81)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_14de93806523db81)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_14de93806523db81)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_14de93806523db81)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_14de93806523db81)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_14de93806523db81)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_14de93806523db81)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_14de93806523db81)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_14de93806523db81)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_14de93806523db81)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_14de93806523db81)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_14de93806523db81)]
    fn reference_14de93806523db81(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_14de93806523db81"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8396deb6dd30aab2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8396DEB6DD30AAB2,
        GROUP_NAME,
        "count_rust_date_last1_8396deb6dd30aab2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8396deb6dd30aab2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8396deb6dd30aab2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8396deb6dd30aab2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8396deb6dd30aab2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8396deb6dd30aab2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8396deb6dd30aab2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8396deb6dd30aab2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8396deb6dd30aab2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8396deb6dd30aab2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8396deb6dd30aab2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8396deb6dd30aab2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8396deb6dd30aab2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8396deb6dd30aab2)]
    fn rust_8396deb6dd30aab2(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8396deb6dd30aab2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8396deb6dd30aab2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8396DEB6DD30AAB2,
        GROUP_NAME,
        "count_rust_date_last1_8396deb6dd30aab2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8396deb6dd30aab2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8396deb6dd30aab2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8396deb6dd30aab2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8396deb6dd30aab2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8396deb6dd30aab2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8396deb6dd30aab2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8396deb6dd30aab2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8396deb6dd30aab2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8396deb6dd30aab2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8396deb6dd30aab2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8396deb6dd30aab2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8396deb6dd30aab2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8396deb6dd30aab2)]
    fn reference_8396deb6dd30aab2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8396deb6dd30aab2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d90543e301f30715(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D90543E301F30715,
        GROUP_NAME,
        "count_rust_period_range_d90543e301f30715"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d90543e301f30715)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d90543e301f30715)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d90543e301f30715)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d90543e301f30715)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d90543e301f30715)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d90543e301f30715)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d90543e301f30715)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d90543e301f30715)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d90543e301f30715)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d90543e301f30715)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d90543e301f30715)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d90543e301f30715)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d90543e301f30715)]
    fn rust_d90543e301f30715(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d90543e301f30715"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d90543e301f30715(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D90543E301F30715,
        GROUP_NAME,
        "count_rust_period_range_d90543e301f30715"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d90543e301f30715)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d90543e301f30715)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d90543e301f30715)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d90543e301f30715)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d90543e301f30715)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d90543e301f30715)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d90543e301f30715)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d90543e301f30715)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d90543e301f30715)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d90543e301f30715)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d90543e301f30715)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d90543e301f30715)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d90543e301f30715)]
    fn reference_d90543e301f30715(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d90543e301f30715"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_16e0451309b8931a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_16E0451309B8931A,
        GROUP_NAME,
        "count_rust_x0a_x0d_hotkey_1_16e0451309b8931a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_16e0451309b8931a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_16e0451309b8931a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_16e0451309b8931a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_16e0451309b8931a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_16e0451309b8931a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_16e0451309b8931a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_16e0451309b8931a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_16e0451309b8931a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_16e0451309b8931a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_16e0451309b8931a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_16e0451309b8931a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_16e0451309b8931a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_16e0451309b8931a)]
    fn rust_16e0451309b8931a(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_16e0451309b8931a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_16e0451309b8931a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_16E0451309B8931A,
        GROUP_NAME,
        "count_rust_x0a_x0d_hotkey_1_16e0451309b8931a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_16e0451309b8931a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_16e0451309b8931a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_16e0451309b8931a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_16e0451309b8931a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_16e0451309b8931a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_16e0451309b8931a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_16e0451309b8931a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_16e0451309b8931a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_16e0451309b8931a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_16e0451309b8931a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_16e0451309b8931a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_16e0451309b8931a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_16e0451309b8931a)]
    fn reference_16e0451309b8931a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_16e0451309b8931a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4108b00bc591e571(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4108B00BC591E571,
        GROUP_NAME,
        "count_rust_cc_hr_ss_tr_4108b00bc591e571"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4108b00bc591e571)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4108b00bc591e571)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4108b00bc591e571)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4108b00bc591e571)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4108b00bc591e571)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4108b00bc591e571)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4108b00bc591e571)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4108b00bc591e571)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4108b00bc591e571)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4108b00bc591e571)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4108b00bc591e571)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4108b00bc591e571)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4108b00bc591e571)]
    fn rust_4108b00bc591e571(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4108b00bc591e571"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4108b00bc591e571(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4108B00BC591E571,
        GROUP_NAME,
        "count_rust_cc_hr_ss_tr_4108b00bc591e571"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4108b00bc591e571)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4108b00bc591e571)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4108b00bc591e571)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4108b00bc591e571)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4108b00bc591e571)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4108b00bc591e571)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4108b00bc591e571)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4108b00bc591e571)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4108b00bc591e571)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4108b00bc591e571)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4108b00bc591e571)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4108b00bc591e571)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4108b00bc591e571)]
    fn reference_4108b00bc591e571(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4108b00bc591e571"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_398cf8d2e630df9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_398CF8D2E630DF9E,
        GROUP_NAME,
        "count_rust_89a_fa_f_0_398cf8d2e630df9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_398cf8d2e630df9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_398cf8d2e630df9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_398cf8d2e630df9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_398cf8d2e630df9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_398cf8d2e630df9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_398cf8d2e630df9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_398cf8d2e630df9e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_398cf8d2e630df9e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_398cf8d2e630df9e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_398cf8d2e630df9e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_398cf8d2e630df9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_398cf8d2e630df9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_398cf8d2e630df9e)]
    fn rust_398cf8d2e630df9e(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_398cf8d2e630df9e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_398cf8d2e630df9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_398CF8D2E630DF9E,
        GROUP_NAME,
        "count_rust_89a_fa_f_0_398cf8d2e630df9e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_398cf8d2e630df9e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_398cf8d2e630df9e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_398cf8d2e630df9e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_398cf8d2e630df9e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_398cf8d2e630df9e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_398cf8d2e630df9e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_398cf8d2e630df9e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_398cf8d2e630df9e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_398cf8d2e630df9e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_398cf8d2e630df9e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_398cf8d2e630df9e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_398cf8d2e630df9e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_398cf8d2e630df9e)]
    fn reference_398cf8d2e630df9e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_398cf8d2e630df9e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a841d87c715f5c0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A841D87C715F5C0A,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_a841d87c715f5c0a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a841d87c715f5c0a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a841d87c715f5c0a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a841d87c715f5c0a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a841d87c715f5c0a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a841d87c715f5c0a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a841d87c715f5c0a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a841d87c715f5c0a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a841d87c715f5c0a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a841d87c715f5c0a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a841d87c715f5c0a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a841d87c715f5c0a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a841d87c715f5c0a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a841d87c715f5c0a)]
    fn rust_a841d87c715f5c0a(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a841d87c715f5c0a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a841d87c715f5c0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A841D87C715F5C0A,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_a841d87c715f5c0a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a841d87c715f5c0a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a841d87c715f5c0a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a841d87c715f5c0a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a841d87c715f5c0a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a841d87c715f5c0a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a841d87c715f5c0a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a841d87c715f5c0a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a841d87c715f5c0a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a841d87c715f5c0a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a841d87c715f5c0a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a841d87c715f5c0a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a841d87c715f5c0a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a841d87c715f5c0a)]
    fn reference_a841d87c715f5c0a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a841d87c715f5c0a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_11dfdede67a0c767(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_11DFDEDE67A0C767, GROUP_NAME, "count_rust_patch_11dfdede67a0c767")]
    #[bench::empty(args = (0usize), setup = setup_rust_11dfdede67a0c767)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_11dfdede67a0c767)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_11dfdede67a0c767)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_11dfdede67a0c767)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_11dfdede67a0c767)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_11dfdede67a0c767)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_11dfdede67a0c767)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_11dfdede67a0c767)]
    #[bench::space_run(args = (8usize), setup = setup_rust_11dfdede67a0c767)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_11dfdede67a0c767)]
    #[bench::alternating(args = (10usize), setup = setup_rust_11dfdede67a0c767)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_11dfdede67a0c767)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_11dfdede67a0c767)]
    fn rust_11dfdede67a0c767(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_11dfdede67a0c767"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11dfdede67a0c767(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11DFDEDE67A0C767,
        GROUP_NAME,
        "count_rust_patch_11dfdede67a0c767"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11dfdede67a0c767)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11dfdede67a0c767)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11dfdede67a0c767)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11dfdede67a0c767)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11dfdede67a0c767)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11dfdede67a0c767)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11dfdede67a0c767)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11dfdede67a0c767)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11dfdede67a0c767)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11dfdede67a0c767)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11dfdede67a0c767)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11dfdede67a0c767)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11dfdede67a0c767)]
    fn reference_11dfdede67a0c767(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11dfdede67a0c767"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e3e3019a61cae66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2E3E3019A61CAE66,
        GROUP_NAME,
        "count_rust_a_z0_9_2e3e3019a61cae66"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2e3e3019a61cae66)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e3e3019a61cae66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e3e3019a61cae66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e3e3019a61cae66)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e3e3019a61cae66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e3e3019a61cae66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e3e3019a61cae66)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e3e3019a61cae66)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e3e3019a61cae66)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e3e3019a61cae66)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e3e3019a61cae66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e3e3019a61cae66)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e3e3019a61cae66)]
    fn rust_2e3e3019a61cae66(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e3e3019a61cae66"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e3e3019a61cae66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E3E3019A61CAE66,
        GROUP_NAME,
        "count_rust_a_z0_9_2e3e3019a61cae66"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e3e3019a61cae66)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e3e3019a61cae66)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e3e3019a61cae66)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e3e3019a61cae66)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e3e3019a61cae66)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e3e3019a61cae66)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e3e3019a61cae66)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e3e3019a61cae66)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e3e3019a61cae66)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e3e3019a61cae66)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e3e3019a61cae66)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e3e3019a61cae66)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e3e3019a61cae66)]
    fn reference_2e3e3019a61cae66(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e3e3019a61cae66"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f0f87ebbdca33f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3F0F87EBBDCA33F8, GROUP_NAME, "count_rust_diff_3f0f87ebbdca33f8")]
    #[bench::empty(args = (0usize), setup = setup_rust_3f0f87ebbdca33f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f0f87ebbdca33f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f0f87ebbdca33f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f0f87ebbdca33f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f0f87ebbdca33f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f0f87ebbdca33f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f0f87ebbdca33f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f0f87ebbdca33f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f0f87ebbdca33f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f0f87ebbdca33f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f0f87ebbdca33f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f0f87ebbdca33f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f0f87ebbdca33f8)]
    fn rust_3f0f87ebbdca33f8(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f0f87ebbdca33f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f0f87ebbdca33f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F0F87EBBDCA33F8,
        GROUP_NAME,
        "count_rust_diff_3f0f87ebbdca33f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f0f87ebbdca33f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f0f87ebbdca33f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f0f87ebbdca33f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f0f87ebbdca33f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f0f87ebbdca33f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f0f87ebbdca33f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f0f87ebbdca33f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f0f87ebbdca33f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f0f87ebbdca33f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f0f87ebbdca33f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f0f87ebbdca33f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f0f87ebbdca33f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f0f87ebbdca33f8)]
    fn reference_3f0f87ebbdca33f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f0f87ebbdca33f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5c6a7f2b629d3aa1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5C6A7F2B629D3AA1,
        GROUP_NAME,
        "count_rust_goto_e_r_5c6a7f2b629d3aa1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5c6a7f2b629d3aa1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5c6a7f2b629d3aa1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5c6a7f2b629d3aa1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5c6a7f2b629d3aa1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5c6a7f2b629d3aa1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5c6a7f2b629d3aa1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5c6a7f2b629d3aa1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5c6a7f2b629d3aa1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5c6a7f2b629d3aa1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5c6a7f2b629d3aa1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5c6a7f2b629d3aa1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5c6a7f2b629d3aa1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5c6a7f2b629d3aa1)]
    fn rust_5c6a7f2b629d3aa1(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5c6a7f2b629d3aa1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5c6a7f2b629d3aa1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5C6A7F2B629D3AA1,
        GROUP_NAME,
        "count_rust_goto_e_r_5c6a7f2b629d3aa1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5c6a7f2b629d3aa1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5c6a7f2b629d3aa1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5c6a7f2b629d3aa1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5c6a7f2b629d3aa1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5c6a7f2b629d3aa1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5c6a7f2b629d3aa1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5c6a7f2b629d3aa1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5c6a7f2b629d3aa1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5c6a7f2b629d3aa1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5c6a7f2b629d3aa1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5c6a7f2b629d3aa1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5c6a7f2b629d3aa1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5c6a7f2b629d3aa1)]
    fn reference_5c6a7f2b629d3aa1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5c6a7f2b629d3aa1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9a16fe535f30f1ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9A16FE535F30F1EE, GROUP_NAME, "count_rust_quote_9a16fe535f30f1ee")]
    #[bench::empty(args = (0usize), setup = setup_rust_9a16fe535f30f1ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9a16fe535f30f1ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9a16fe535f30f1ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9a16fe535f30f1ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9a16fe535f30f1ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9a16fe535f30f1ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9a16fe535f30f1ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9a16fe535f30f1ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9a16fe535f30f1ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9a16fe535f30f1ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9a16fe535f30f1ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9a16fe535f30f1ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9a16fe535f30f1ee)]
    fn rust_9a16fe535f30f1ee(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9a16fe535f30f1ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a16fe535f30f1ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A16FE535F30F1EE,
        GROUP_NAME,
        "count_rust_quote_9a16fe535f30f1ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a16fe535f30f1ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a16fe535f30f1ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a16fe535f30f1ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a16fe535f30f1ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a16fe535f30f1ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a16fe535f30f1ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a16fe535f30f1ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a16fe535f30f1ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a16fe535f30f1ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a16fe535f30f1ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a16fe535f30f1ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a16fe535f30f1ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a16fe535f30f1ee)]
    fn reference_9a16fe535f30f1ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a16fe535f30f1ee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b069251d4ea2c777(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B069251D4EA2C777,
        GROUP_NAME,
        "count_rust_quotedid_0_1_b069251d4ea2c777"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b069251d4ea2c777)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b069251d4ea2c777)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b069251d4ea2c777)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b069251d4ea2c777)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b069251d4ea2c777)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b069251d4ea2c777)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b069251d4ea2c777)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b069251d4ea2c777)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b069251d4ea2c777)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b069251d4ea2c777)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b069251d4ea2c777)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b069251d4ea2c777)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b069251d4ea2c777)]
    fn rust_b069251d4ea2c777(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b069251d4ea2c777"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b069251d4ea2c777(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B069251D4EA2C777,
        GROUP_NAME,
        "count_rust_quotedid_0_1_b069251d4ea2c777"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b069251d4ea2c777)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b069251d4ea2c777)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b069251d4ea2c777)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b069251d4ea2c777)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b069251d4ea2c777)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b069251d4ea2c777)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b069251d4ea2c777)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b069251d4ea2c777)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b069251d4ea2c777)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b069251d4ea2c777)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b069251d4ea2c777)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b069251d4ea2c777)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b069251d4ea2c777)]
    fn reference_b069251d4ea2c777(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b069251d4ea2c777"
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
                criterion::BenchmarkId::new(RUST_2879A09D713EE1AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2879a09d713ee1aa(regime);
                    bencher.iter(|| rust_2879a09d713ee1aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2879A09D713EE1AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2879a09d713ee1aa(regime);
                    bencher.iter(|| reference_2879a09d713ee1aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_609242D87866F6AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_609242d87866f6ab(regime);
                    bencher.iter(|| rust_609242d87866f6ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_609242D87866F6AB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_609242d87866f6ab(regime);
                    bencher.iter(|| reference_609242d87866f6ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E018176D917A99B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e018176d917a99b(regime);
                    bencher.iter(|| rust_4e018176d917a99b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E018176D917A99B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e018176d917a99b(regime);
                    bencher.iter(|| reference_4e018176d917a99b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_543004B6C23BFFC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_543004b6c23bffc7(regime);
                    bencher.iter(|| rust_543004b6c23bffc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_543004B6C23BFFC7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_543004b6c23bffc7(regime);
                    bencher.iter(|| reference_543004b6c23bffc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_075D0AA86C2AAFA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_075d0aa86c2aafa9(regime);
                    bencher.iter(|| rust_075d0aa86c2aafa9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_075D0AA86C2AAFA9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_075d0aa86c2aafa9(regime);
                    bencher.iter(|| reference_075d0aa86c2aafa9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28056195DB3B5F3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28056195db3b5f3f(regime);
                    bencher.iter(|| rust_28056195db3b5f3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28056195DB3B5F3F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28056195db3b5f3f(regime);
                    bencher.iter(|| reference_28056195db3b5f3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_30C691A4500BE4A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_30c691a4500be4a4(regime);
                    bencher.iter(|| rust_30c691a4500be4a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_30C691A4500BE4A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_30c691a4500be4a4(regime);
                    bencher.iter(|| reference_30c691a4500be4a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_349145CF875CCB71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_349145cf875ccb71(regime);
                    bencher.iter(|| rust_349145cf875ccb71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_349145CF875CCB71.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_349145cf875ccb71(regime);
                    bencher.iter(|| reference_349145cf875ccb71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4211F59731358A02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4211f59731358a02(regime);
                    bencher.iter(|| rust_4211f59731358a02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4211F59731358A02.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4211f59731358a02(regime);
                    bencher.iter(|| reference_4211f59731358a02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FEC03F10E2A0644.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4fec03f10e2a0644(regime);
                    bencher.iter(|| rust_4fec03f10e2a0644(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FEC03F10E2A0644.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4fec03f10e2a0644(regime);
                    bencher.iter(|| reference_4fec03f10e2a0644(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E76A4247A160BD2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e76a4247a160bd2(regime);
                    bencher.iter(|| rust_8e76a4247a160bd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E76A4247A160BD2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e76a4247a160bd2(regime);
                    bencher.iter(|| reference_8e76a4247a160bd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A3C73431E335EC10.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a3c73431e335ec10(regime);
                    bencher.iter(|| rust_a3c73431e335ec10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A3C73431E335EC10.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a3c73431e335ec10(regime);
                    bencher.iter(|| reference_a3c73431e335ec10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BCB4C1770322C02F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bcb4c1770322c02f(regime);
                    bencher.iter(|| rust_bcb4c1770322c02f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BCB4C1770322C02F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bcb4c1770322c02f(regime);
                    bencher.iter(|| reference_bcb4c1770322c02f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E293D56AE3585A29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e293d56ae3585a29(regime);
                    bencher.iter(|| rust_e293d56ae3585a29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E293D56AE3585A29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e293d56ae3585a29(regime);
                    bencher.iter(|| reference_e293d56ae3585a29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_150183680F1D24E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_150183680f1d24e3(regime);
                    bencher.iter(|| rust_150183680f1d24e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_150183680F1D24E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_150183680f1d24e3(regime);
                    bencher.iter(|| reference_150183680f1d24e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E21760A19C498F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e21760a19c498f3(regime);
                    bencher.iter(|| rust_7e21760a19c498f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E21760A19C498F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e21760a19c498f3(regime);
                    bencher.iter(|| reference_7e21760a19c498f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C4EC612184869914.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c4ec612184869914(regime);
                    bencher.iter(|| rust_c4ec612184869914(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C4EC612184869914.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c4ec612184869914(regime);
                    bencher.iter(|| reference_c4ec612184869914(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D9105CC7BA1DB249.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d9105cc7ba1db249(regime);
                    bencher.iter(|| rust_d9105cc7ba1db249(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D9105CC7BA1DB249.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d9105cc7ba1db249(regime);
                    bencher.iter(|| reference_d9105cc7ba1db249(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_93BCD55452298E6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_93bcd55452298e6d(regime);
                    bencher.iter(|| rust_93bcd55452298e6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_93BCD55452298E6D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_93bcd55452298e6d(regime);
                    bencher.iter(|| reference_93bcd55452298e6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_14DE93806523DB81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_14de93806523db81(regime);
                    bencher.iter(|| rust_14de93806523db81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_14DE93806523DB81.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_14de93806523db81(regime);
                    bencher.iter(|| reference_14de93806523db81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8396DEB6DD30AAB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8396deb6dd30aab2(regime);
                    bencher.iter(|| rust_8396deb6dd30aab2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8396DEB6DD30AAB2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8396deb6dd30aab2(regime);
                    bencher.iter(|| reference_8396deb6dd30aab2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D90543E301F30715.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d90543e301f30715(regime);
                    bencher.iter(|| rust_d90543e301f30715(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D90543E301F30715.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d90543e301f30715(regime);
                    bencher.iter(|| reference_d90543e301f30715(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_16E0451309B8931A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_16e0451309b8931a(regime);
                    bencher.iter(|| rust_16e0451309b8931a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_16E0451309B8931A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_16e0451309b8931a(regime);
                    bencher.iter(|| reference_16e0451309b8931a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4108B00BC591E571.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4108b00bc591e571(regime);
                    bencher.iter(|| rust_4108b00bc591e571(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4108B00BC591E571.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4108b00bc591e571(regime);
                    bencher.iter(|| reference_4108b00bc591e571(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_398CF8D2E630DF9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_398cf8d2e630df9e(regime);
                    bencher.iter(|| rust_398cf8d2e630df9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_398CF8D2E630DF9E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_398cf8d2e630df9e(regime);
                    bencher.iter(|| reference_398cf8d2e630df9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A841D87C715F5C0A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a841d87c715f5c0a(regime);
                    bencher.iter(|| rust_a841d87c715f5c0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A841D87C715F5C0A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a841d87c715f5c0a(regime);
                    bencher.iter(|| reference_a841d87c715f5c0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_11DFDEDE67A0C767.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_11dfdede67a0c767(regime);
                    bencher.iter(|| rust_11dfdede67a0c767(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11DFDEDE67A0C767.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11dfdede67a0c767(regime);
                    bencher.iter(|| reference_11dfdede67a0c767(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E3E3019A61CAE66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e3e3019a61cae66(regime);
                    bencher.iter(|| rust_2e3e3019a61cae66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E3E3019A61CAE66.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e3e3019a61cae66(regime);
                    bencher.iter(|| reference_2e3e3019a61cae66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F0F87EBBDCA33F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f0f87ebbdca33f8(regime);
                    bencher.iter(|| rust_3f0f87ebbdca33f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F0F87EBBDCA33F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f0f87ebbdca33f8(regime);
                    bencher.iter(|| reference_3f0f87ebbdca33f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5C6A7F2B629D3AA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5c6a7f2b629d3aa1(regime);
                    bencher.iter(|| rust_5c6a7f2b629d3aa1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5C6A7F2B629D3AA1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5c6a7f2b629d3aa1(regime);
                    bencher.iter(|| reference_5c6a7f2b629d3aa1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9A16FE535F30F1EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9a16fe535f30f1ee(regime);
                    bencher.iter(|| rust_9a16fe535f30f1ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A16FE535F30F1EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a16fe535f30f1ee(regime);
                    bencher.iter(|| reference_9a16fe535f30f1ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B069251D4EA2C777.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b069251d4ea2c777(regime);
                    bencher.iter(|| rust_b069251d4ea2c777(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B069251D4EA2C777.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b069251d4ea2c777(regime);
                    bencher.iter(|| reference_b069251d4ea2c777(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_2879A09D713EE1AA , REFERENCE_2879A09D713EE1AA , RUST_609242D87866F6AB , REFERENCE_609242D87866F6AB , RUST_4E018176D917A99B , REFERENCE_4E018176D917A99B , RUST_543004B6C23BFFC7 , REFERENCE_543004B6C23BFFC7 , RUST_075D0AA86C2AAFA9 , REFERENCE_075D0AA86C2AAFA9 , RUST_28056195DB3B5F3F , REFERENCE_28056195DB3B5F3F , RUST_30C691A4500BE4A4 , REFERENCE_30C691A4500BE4A4 , RUST_349145CF875CCB71 , REFERENCE_349145CF875CCB71 , RUST_4211F59731358A02 , REFERENCE_4211F59731358A02 , RUST_4FEC03F10E2A0644 , REFERENCE_4FEC03F10E2A0644 , RUST_8E76A4247A160BD2 , REFERENCE_8E76A4247A160BD2 , RUST_A3C73431E335EC10 , REFERENCE_A3C73431E335EC10 , RUST_BCB4C1770322C02F , REFERENCE_BCB4C1770322C02F , RUST_E293D56AE3585A29 , REFERENCE_E293D56AE3585A29 , RUST_150183680F1D24E3 , REFERENCE_150183680F1D24E3 , RUST_7E21760A19C498F3 , REFERENCE_7E21760A19C498F3 , RUST_C4EC612184869914 , REFERENCE_C4EC612184869914 , RUST_D9105CC7BA1DB249 , REFERENCE_D9105CC7BA1DB249 , RUST_93BCD55452298E6D , REFERENCE_93BCD55452298E6D , RUST_14DE93806523DB81 , REFERENCE_14DE93806523DB81 , RUST_8396DEB6DD30AAB2 , REFERENCE_8396DEB6DD30AAB2 , RUST_D90543E301F30715 , REFERENCE_D90543E301F30715 , RUST_16E0451309B8931A , REFERENCE_16E0451309B8931A , RUST_4108B00BC591E571 , REFERENCE_4108B00BC591E571 , RUST_398CF8D2E630DF9E , REFERENCE_398CF8D2E630DF9E , RUST_A841D87C715F5C0A , REFERENCE_A841D87C715F5C0A , RUST_11DFDEDE67A0C767 , REFERENCE_11DFDEDE67A0C767 , RUST_2E3E3019A61CAE66 , REFERENCE_2E3E3019A61CAE66 , RUST_3F0F87EBBDCA33F8 , REFERENCE_3F0F87EBBDCA33F8 , RUST_5C6A7F2B629D3AA1 , REFERENCE_5C6A7F2B629D3AA1 , RUST_9A16FE535F30F1EE , REFERENCE_9A16FE535F30F1EE , RUST_B069251D4EA2C777 , REFERENCE_B069251D4EA2C777] , } , } ,);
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
