//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_capture_ascii_anchored_000";
regexity::regex!(Native0, "(Pocket Casts)$", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(Pocket Casts)$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(Player FM)$", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(Player FM)$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^(</)(template)(>)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^(</)(template)(>)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^(git-svn-id: )", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^(git-svn-id: )", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^(Lavf)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^(Lavf)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^(Nokia)", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^(Nokia)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^(Ice)$", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^(Ice)$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^(grab)\\b", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^(grab)\\b", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^(Stitcher)/iOS", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^(Stitcher)/iOS", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^(Stitcher)/Android", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^(Stitcher)/Android", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\Ain:(likes)\\z", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\Ain:(likes)\\z", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\Ain:(bookmarks)\\z", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\Ain:(bookmarks)\\z", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "\\b(test_harness\\(\\$\\(TEST_VERBOSE\\), )",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "\\b(test_harness\\(\\$\\(TEST_VERBOSE\\), )",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\b(publish)\\b", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\b(publish)\\b", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\b(Kobo Touch)\\b", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\b(Kobo Touch)\\b", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\b(instanceof)\\b", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\b(instanceof)\\b", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\b(namespace)\\b", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\b(namespace)\\b", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\b(Trace)\\b:", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\b(Trace)\\b:", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\b(default):", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\b(default):", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\betc/(UPRGADING\\.mysql)\\b", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\betc/(UPRGADING\\.mysql)\\b", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\betc/(RT_Config)\\.pm\\b", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\betc/(RT_Config)\\.pm\\b", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
static ENTRIES: [support::Entry; 21usize] = [
    support::Entry {
        local: 0usize,
        index: 2101usize,
        id: "413ed4366767a72c",
        pattern: "(Pocket Casts)$",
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
        index: 2099usize,
        id: "52f664b903b59ebe",
        pattern: "(Player FM)$",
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
        index: 8979usize,
        id: "1c83d22fff3d0e95",
        pattern: "^(</)(template)(>)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/vuejs/vetur/blob/96aaa707f8ca629f0883c57a47adb0e58995936d/syntaxes/vue.tmLanguage.json",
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
        index: 10150usize,
        id: "b50de2b24c75f4a2",
        pattern: "^(git-svn-id: )",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-svn.perl",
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
        index: 9566usize,
        id: "c9d2668d2c00cc03",
        pattern: "^(Lavf)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 9579usize,
        id: "e9f294249e5abcd6",
        pattern: "^(Nokia)",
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
        index: 9562usize,
        id: "64ecb2bc0a37f393",
        pattern: "^(Ice)$",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 10154usize,
        id: "fd7fce5b985023ca",
        pattern: "^(grab)\\b",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 9600usize,
        id: "3afca15bb841f9d2",
        pattern: "^(Stitcher)/iOS",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 9599usize,
        id: "d16be219d3db8b00",
        pattern: "^(Stitcher)/Android",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 7252usize,
        id: "afa94cb32334f312",
        pattern: "\\Ain:(likes)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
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
        index: 7250usize,
        id: "b75cfe5b0521aff9",
        pattern: "\\Ain:(bookmarks)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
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
        index: 7741usize,
        id: "9a2dfde7d48d7cc7",
        pattern: "\\b(test_harness\\(\\$\\(TEST_VERBOSE\\), )",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/testdist/MI-EUMM/inc/Module/Install/Makefile.pm",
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
        index: 7738usize,
        id: "80ea7d87b756a099",
        pattern: "\\b(publish)\\b",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/build/mkupdates/listpromotable",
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
        index: 7637usize,
        id: "9dd1075fc6b02514",
        pattern: "\\b(Kobo Touch)\\b",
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
        index: 7708usize,
        id: "c0a0ad50de57b300",
        pattern: "\\b(instanceof)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/georgewfraser/java-language-server/blob/58daaa29a0e2fe22764283607da6801cf8b493b9/lib/java.tmLanguage.json",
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
        index: 7723usize,
        id: "e4814611d4f602e1",
        pattern: "\\b(namespace)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/sashi0034/angel-lsp/blob/7bc77b071dc6e4dd3872a20f84c7211d73b47b3e/angelscript.tmLanguage.json",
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
        index: 7645usize,
        id: "b7cb2dbf9ba96e87",
        pattern: "\\b(Trace)\\b:",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/TerosTechnology/vscode-terosHDL/blob/504877a59819644f9c7ae204fbe88cc5854951e5/syntaxes/log.tmLanguage.json",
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
        index: 7687usize,
        id: "0664501eca31ed49",
        pattern: "\\b(default):",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/georgewfraser/java-language-server/blob/58daaa29a0e2fe22764283607da6801cf8b493b9/lib/java.tmLanguage.json",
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
        index: 7893usize,
        id: "5ff32a1c0b44169c",
        pattern: "\\betc/(UPRGADING\\.mysql)\\b",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/devel/tools/rt-static-docs",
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
        index: 7892usize,
        id: "4f20d22dbd8df0c7",
        pattern: "\\betc/(RT_Config)\\.pm\\b",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/devel/tools/rt-static-docs",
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
];
mod measurements {
    use super::*;
    fn setup_native_413ed4366767a72c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_413ED4366767A72C,
        GROUP_NAME,
        "count_pcre_pocket_casts_413ed4366767a72c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_413ed4366767a72c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_413ed4366767a72c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_413ed4366767a72c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_413ed4366767a72c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_413ed4366767a72c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_413ed4366767a72c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_413ed4366767a72c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_413ed4366767a72c)]
    #[bench::space_run(args = (8usize), setup = setup_native_413ed4366767a72c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_413ed4366767a72c)]
    #[bench::alternating(args = (10usize), setup = setup_native_413ed4366767a72c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_413ed4366767a72c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_413ed4366767a72c)]
    fn native_413ed4366767a72c(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_413ed4366767a72c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_413ed4366767a72c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_413ED4366767A72C,
        GROUP_NAME,
        "count_rust_pocket_casts_413ed4366767a72c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_413ed4366767a72c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_413ed4366767a72c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_413ed4366767a72c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_413ed4366767a72c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_413ed4366767a72c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_413ed4366767a72c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_413ed4366767a72c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_413ed4366767a72c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_413ed4366767a72c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_413ed4366767a72c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_413ed4366767a72c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_413ed4366767a72c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_413ed4366767a72c)]
    fn rust_413ed4366767a72c(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_413ed4366767a72c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_413ed4366767a72c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_413ED4366767A72C,
        GROUP_NAME,
        "count_rust_pocket_casts_413ed4366767a72c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_413ed4366767a72c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_413ed4366767a72c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_413ed4366767a72c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_413ed4366767a72c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_413ed4366767a72c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_413ed4366767a72c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_413ed4366767a72c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_413ed4366767a72c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_413ed4366767a72c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_413ed4366767a72c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_413ed4366767a72c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_413ed4366767a72c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_413ed4366767a72c)]
    fn reference_413ed4366767a72c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_413ed4366767a72c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_52f664b903b59ebe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_52F664B903B59EBE,
        GROUP_NAME,
        "count_pcre_player_fm_52f664b903b59ebe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_52f664b903b59ebe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_52f664b903b59ebe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_52f664b903b59ebe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_52f664b903b59ebe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_52f664b903b59ebe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_52f664b903b59ebe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_52f664b903b59ebe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_52f664b903b59ebe)]
    #[bench::space_run(args = (8usize), setup = setup_native_52f664b903b59ebe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_52f664b903b59ebe)]
    #[bench::alternating(args = (10usize), setup = setup_native_52f664b903b59ebe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_52f664b903b59ebe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_52f664b903b59ebe)]
    fn native_52f664b903b59ebe(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_52f664b903b59ebe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52f664b903b59ebe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_52F664B903B59EBE,
        GROUP_NAME,
        "count_rust_player_fm_52f664b903b59ebe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_52f664b903b59ebe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52f664b903b59ebe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52f664b903b59ebe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52f664b903b59ebe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52f664b903b59ebe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52f664b903b59ebe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52f664b903b59ebe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52f664b903b59ebe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52f664b903b59ebe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52f664b903b59ebe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52f664b903b59ebe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52f664b903b59ebe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52f664b903b59ebe)]
    fn rust_52f664b903b59ebe(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52f664b903b59ebe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52f664b903b59ebe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52F664B903B59EBE,
        GROUP_NAME,
        "count_rust_player_fm_52f664b903b59ebe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52f664b903b59ebe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52f664b903b59ebe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52f664b903b59ebe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52f664b903b59ebe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52f664b903b59ebe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52f664b903b59ebe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52f664b903b59ebe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52f664b903b59ebe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52f664b903b59ebe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52f664b903b59ebe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52f664b903b59ebe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52f664b903b59ebe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52f664b903b59ebe)]
    fn reference_52f664b903b59ebe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52f664b903b59ebe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1c83d22fff3d0e95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1C83D22FFF3D0E95,
        GROUP_NAME,
        "count_rust_template_1c83d22fff3d0e95"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1c83d22fff3d0e95)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1c83d22fff3d0e95)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1c83d22fff3d0e95)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1c83d22fff3d0e95)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1c83d22fff3d0e95)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1c83d22fff3d0e95)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1c83d22fff3d0e95)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1c83d22fff3d0e95)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1c83d22fff3d0e95)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1c83d22fff3d0e95)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1c83d22fff3d0e95)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1c83d22fff3d0e95)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1c83d22fff3d0e95)]
    fn rust_1c83d22fff3d0e95(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1c83d22fff3d0e95"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1c83d22fff3d0e95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1C83D22FFF3D0E95,
        GROUP_NAME,
        "count_rust_template_1c83d22fff3d0e95"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1c83d22fff3d0e95)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1c83d22fff3d0e95)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1c83d22fff3d0e95)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1c83d22fff3d0e95)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1c83d22fff3d0e95)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1c83d22fff3d0e95)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1c83d22fff3d0e95)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1c83d22fff3d0e95)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1c83d22fff3d0e95)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1c83d22fff3d0e95)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1c83d22fff3d0e95)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1c83d22fff3d0e95)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1c83d22fff3d0e95)]
    fn reference_1c83d22fff3d0e95(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1c83d22fff3d0e95"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b50de2b24c75f4a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B50DE2B24C75F4A2,
        GROUP_NAME,
        "count_rust_git_svn_id_b50de2b24c75f4a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b50de2b24c75f4a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b50de2b24c75f4a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b50de2b24c75f4a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b50de2b24c75f4a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b50de2b24c75f4a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b50de2b24c75f4a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b50de2b24c75f4a2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b50de2b24c75f4a2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b50de2b24c75f4a2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b50de2b24c75f4a2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b50de2b24c75f4a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b50de2b24c75f4a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b50de2b24c75f4a2)]
    fn rust_b50de2b24c75f4a2(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b50de2b24c75f4a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b50de2b24c75f4a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B50DE2B24C75F4A2,
        GROUP_NAME,
        "count_rust_git_svn_id_b50de2b24c75f4a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b50de2b24c75f4a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b50de2b24c75f4a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b50de2b24c75f4a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b50de2b24c75f4a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b50de2b24c75f4a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b50de2b24c75f4a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b50de2b24c75f4a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b50de2b24c75f4a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b50de2b24c75f4a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b50de2b24c75f4a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b50de2b24c75f4a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b50de2b24c75f4a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b50de2b24c75f4a2)]
    fn reference_b50de2b24c75f4a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b50de2b24c75f4a2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c9d2668d2c00cc03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C9D2668D2C00CC03, GROUP_NAME, "count_rust_lavf_c9d2668d2c00cc03")]
    #[bench::empty(args = (0usize), setup = setup_rust_c9d2668d2c00cc03)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c9d2668d2c00cc03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c9d2668d2c00cc03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c9d2668d2c00cc03)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c9d2668d2c00cc03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c9d2668d2c00cc03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c9d2668d2c00cc03)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c9d2668d2c00cc03)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c9d2668d2c00cc03)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c9d2668d2c00cc03)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c9d2668d2c00cc03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c9d2668d2c00cc03)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c9d2668d2c00cc03)]
    fn rust_c9d2668d2c00cc03(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c9d2668d2c00cc03"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c9d2668d2c00cc03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C9D2668D2C00CC03,
        GROUP_NAME,
        "count_rust_lavf_c9d2668d2c00cc03"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c9d2668d2c00cc03)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c9d2668d2c00cc03)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c9d2668d2c00cc03)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c9d2668d2c00cc03)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c9d2668d2c00cc03)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c9d2668d2c00cc03)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c9d2668d2c00cc03)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c9d2668d2c00cc03)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c9d2668d2c00cc03)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c9d2668d2c00cc03)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c9d2668d2c00cc03)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c9d2668d2c00cc03)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c9d2668d2c00cc03)]
    fn reference_c9d2668d2c00cc03(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c9d2668d2c00cc03"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9f294249e5abcd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E9F294249E5ABCD6, GROUP_NAME, "count_rust_nokia_e9f294249e5abcd6")]
    #[bench::empty(args = (0usize), setup = setup_rust_e9f294249e5abcd6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9f294249e5abcd6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9f294249e5abcd6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9f294249e5abcd6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9f294249e5abcd6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9f294249e5abcd6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9f294249e5abcd6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9f294249e5abcd6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9f294249e5abcd6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9f294249e5abcd6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9f294249e5abcd6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9f294249e5abcd6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9f294249e5abcd6)]
    fn rust_e9f294249e5abcd6(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9f294249e5abcd6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9f294249e5abcd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9F294249E5ABCD6,
        GROUP_NAME,
        "count_rust_nokia_e9f294249e5abcd6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9f294249e5abcd6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9f294249e5abcd6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9f294249e5abcd6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9f294249e5abcd6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9f294249e5abcd6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9f294249e5abcd6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9f294249e5abcd6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9f294249e5abcd6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9f294249e5abcd6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9f294249e5abcd6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9f294249e5abcd6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9f294249e5abcd6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9f294249e5abcd6)]
    fn reference_e9f294249e5abcd6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9f294249e5abcd6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_64ecb2bc0a37f393(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_64ECB2BC0A37F393, GROUP_NAME, "count_pcre_ice_64ecb2bc0a37f393")]
    #[bench::empty(args = (0usize), setup = setup_native_64ecb2bc0a37f393)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_64ecb2bc0a37f393)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_64ecb2bc0a37f393)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_64ecb2bc0a37f393)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_64ecb2bc0a37f393)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_64ecb2bc0a37f393)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_64ecb2bc0a37f393)]
    #[bench::zero_run(args = (7usize), setup = setup_native_64ecb2bc0a37f393)]
    #[bench::space_run(args = (8usize), setup = setup_native_64ecb2bc0a37f393)]
    #[bench::newline_run(args = (9usize), setup = setup_native_64ecb2bc0a37f393)]
    #[bench::alternating(args = (10usize), setup = setup_native_64ecb2bc0a37f393)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_64ecb2bc0a37f393)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_64ecb2bc0a37f393)]
    fn native_64ecb2bc0a37f393(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_64ecb2bc0a37f393"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_64ecb2bc0a37f393(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_64ECB2BC0A37F393, GROUP_NAME, "count_rust_ice_64ecb2bc0a37f393")]
    #[bench::empty(args = (0usize), setup = setup_rust_64ecb2bc0a37f393)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_64ecb2bc0a37f393)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_64ecb2bc0a37f393)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_64ecb2bc0a37f393)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_64ecb2bc0a37f393)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_64ecb2bc0a37f393)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_64ecb2bc0a37f393)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_64ecb2bc0a37f393)]
    #[bench::space_run(args = (8usize), setup = setup_rust_64ecb2bc0a37f393)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_64ecb2bc0a37f393)]
    #[bench::alternating(args = (10usize), setup = setup_rust_64ecb2bc0a37f393)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_64ecb2bc0a37f393)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_64ecb2bc0a37f393)]
    fn rust_64ecb2bc0a37f393(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_64ecb2bc0a37f393"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_64ecb2bc0a37f393(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_64ECB2BC0A37F393,
        GROUP_NAME,
        "count_rust_ice_64ecb2bc0a37f393"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_64ecb2bc0a37f393)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_64ecb2bc0a37f393)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_64ecb2bc0a37f393)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_64ecb2bc0a37f393)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_64ecb2bc0a37f393)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_64ecb2bc0a37f393)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_64ecb2bc0a37f393)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_64ecb2bc0a37f393)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_64ecb2bc0a37f393)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_64ecb2bc0a37f393)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_64ecb2bc0a37f393)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_64ecb2bc0a37f393)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_64ecb2bc0a37f393)]
    fn reference_64ecb2bc0a37f393(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_64ecb2bc0a37f393"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd7fce5b985023ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FD7FCE5B985023CA,
        GROUP_NAME,
        "count_rust_grab_b_fd7fce5b985023ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fd7fce5b985023ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd7fce5b985023ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd7fce5b985023ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd7fce5b985023ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd7fce5b985023ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd7fce5b985023ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd7fce5b985023ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd7fce5b985023ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd7fce5b985023ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd7fce5b985023ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd7fce5b985023ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd7fce5b985023ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd7fce5b985023ca)]
    fn rust_fd7fce5b985023ca(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd7fce5b985023ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd7fce5b985023ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD7FCE5B985023CA,
        GROUP_NAME,
        "count_rust_grab_b_fd7fce5b985023ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd7fce5b985023ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd7fce5b985023ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd7fce5b985023ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd7fce5b985023ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd7fce5b985023ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd7fce5b985023ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd7fce5b985023ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd7fce5b985023ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd7fce5b985023ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd7fce5b985023ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd7fce5b985023ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd7fce5b985023ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd7fce5b985023ca)]
    fn reference_fd7fce5b985023ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd7fce5b985023ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3afca15bb841f9d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3AFCA15BB841F9D2,
        GROUP_NAME,
        "count_rust_stitcher_ios_3afca15bb841f9d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3afca15bb841f9d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3afca15bb841f9d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3afca15bb841f9d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3afca15bb841f9d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3afca15bb841f9d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3afca15bb841f9d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3afca15bb841f9d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3afca15bb841f9d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3afca15bb841f9d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3afca15bb841f9d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3afca15bb841f9d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3afca15bb841f9d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3afca15bb841f9d2)]
    fn rust_3afca15bb841f9d2(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3afca15bb841f9d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3afca15bb841f9d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3AFCA15BB841F9D2,
        GROUP_NAME,
        "count_rust_stitcher_ios_3afca15bb841f9d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3afca15bb841f9d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3afca15bb841f9d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3afca15bb841f9d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3afca15bb841f9d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3afca15bb841f9d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3afca15bb841f9d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3afca15bb841f9d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3afca15bb841f9d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3afca15bb841f9d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3afca15bb841f9d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3afca15bb841f9d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3afca15bb841f9d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3afca15bb841f9d2)]
    fn reference_3afca15bb841f9d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3afca15bb841f9d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d16be219d3db8b00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D16BE219D3DB8B00,
        GROUP_NAME,
        "count_rust_stitcher_android_d16be219d3db8b00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d16be219d3db8b00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d16be219d3db8b00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d16be219d3db8b00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d16be219d3db8b00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d16be219d3db8b00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d16be219d3db8b00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d16be219d3db8b00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d16be219d3db8b00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d16be219d3db8b00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d16be219d3db8b00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d16be219d3db8b00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d16be219d3db8b00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d16be219d3db8b00)]
    fn rust_d16be219d3db8b00(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d16be219d3db8b00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d16be219d3db8b00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D16BE219D3DB8B00,
        GROUP_NAME,
        "count_rust_stitcher_android_d16be219d3db8b00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d16be219d3db8b00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d16be219d3db8b00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d16be219d3db8b00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d16be219d3db8b00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d16be219d3db8b00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d16be219d3db8b00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d16be219d3db8b00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d16be219d3db8b00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d16be219d3db8b00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d16be219d3db8b00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d16be219d3db8b00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d16be219d3db8b00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d16be219d3db8b00)]
    fn reference_d16be219d3db8b00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d16be219d3db8b00"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_afa94cb32334f312(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AFA94CB32334F312,
        GROUP_NAME,
        "count_rust_ain_likes_z_afa94cb32334f312"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_afa94cb32334f312)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_afa94cb32334f312)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_afa94cb32334f312)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_afa94cb32334f312)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_afa94cb32334f312)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_afa94cb32334f312)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_afa94cb32334f312)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_afa94cb32334f312)]
    #[bench::space_run(args = (8usize), setup = setup_rust_afa94cb32334f312)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_afa94cb32334f312)]
    #[bench::alternating(args = (10usize), setup = setup_rust_afa94cb32334f312)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_afa94cb32334f312)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_afa94cb32334f312)]
    fn rust_afa94cb32334f312(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_afa94cb32334f312"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_afa94cb32334f312(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AFA94CB32334F312,
        GROUP_NAME,
        "count_rust_ain_likes_z_afa94cb32334f312"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_afa94cb32334f312)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_afa94cb32334f312)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_afa94cb32334f312)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_afa94cb32334f312)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_afa94cb32334f312)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_afa94cb32334f312)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_afa94cb32334f312)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_afa94cb32334f312)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_afa94cb32334f312)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_afa94cb32334f312)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_afa94cb32334f312)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_afa94cb32334f312)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_afa94cb32334f312)]
    fn reference_afa94cb32334f312(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_afa94cb32334f312"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b75cfe5b0521aff9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B75CFE5B0521AFF9,
        GROUP_NAME,
        "count_rust_ain_bookmarks_z_b75cfe5b0521aff9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b75cfe5b0521aff9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b75cfe5b0521aff9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b75cfe5b0521aff9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b75cfe5b0521aff9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b75cfe5b0521aff9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b75cfe5b0521aff9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b75cfe5b0521aff9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b75cfe5b0521aff9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b75cfe5b0521aff9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b75cfe5b0521aff9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b75cfe5b0521aff9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b75cfe5b0521aff9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b75cfe5b0521aff9)]
    fn rust_b75cfe5b0521aff9(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b75cfe5b0521aff9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b75cfe5b0521aff9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B75CFE5B0521AFF9,
        GROUP_NAME,
        "count_rust_ain_bookmarks_z_b75cfe5b0521aff9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b75cfe5b0521aff9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b75cfe5b0521aff9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b75cfe5b0521aff9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b75cfe5b0521aff9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b75cfe5b0521aff9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b75cfe5b0521aff9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b75cfe5b0521aff9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b75cfe5b0521aff9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b75cfe5b0521aff9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b75cfe5b0521aff9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b75cfe5b0521aff9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b75cfe5b0521aff9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b75cfe5b0521aff9)]
    fn reference_b75cfe5b0521aff9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b75cfe5b0521aff9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9a2dfde7d48d7cc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9A2DFDE7D48D7CC7,
        GROUP_NAME,
        "count_rust_b_test_harness_test_9a2dfde7d48d7cc7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9a2dfde7d48d7cc7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9a2dfde7d48d7cc7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9a2dfde7d48d7cc7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9a2dfde7d48d7cc7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9a2dfde7d48d7cc7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9a2dfde7d48d7cc7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9a2dfde7d48d7cc7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9a2dfde7d48d7cc7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9a2dfde7d48d7cc7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9a2dfde7d48d7cc7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9a2dfde7d48d7cc7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9a2dfde7d48d7cc7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9a2dfde7d48d7cc7)]
    fn rust_9a2dfde7d48d7cc7(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9a2dfde7d48d7cc7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a2dfde7d48d7cc7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A2DFDE7D48D7CC7,
        GROUP_NAME,
        "count_rust_b_test_harness_test_9a2dfde7d48d7cc7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a2dfde7d48d7cc7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a2dfde7d48d7cc7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a2dfde7d48d7cc7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a2dfde7d48d7cc7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a2dfde7d48d7cc7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a2dfde7d48d7cc7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a2dfde7d48d7cc7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a2dfde7d48d7cc7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a2dfde7d48d7cc7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a2dfde7d48d7cc7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a2dfde7d48d7cc7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a2dfde7d48d7cc7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a2dfde7d48d7cc7)]
    fn reference_9a2dfde7d48d7cc7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a2dfde7d48d7cc7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_80ea7d87b756a099(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_80EA7D87B756A099,
        GROUP_NAME,
        "count_rust_b_publish_b_80ea7d87b756a099"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_80ea7d87b756a099)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80ea7d87b756a099)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80ea7d87b756a099)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80ea7d87b756a099)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80ea7d87b756a099)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80ea7d87b756a099)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80ea7d87b756a099)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80ea7d87b756a099)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80ea7d87b756a099)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80ea7d87b756a099)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80ea7d87b756a099)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80ea7d87b756a099)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80ea7d87b756a099)]
    fn rust_80ea7d87b756a099(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80ea7d87b756a099"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80ea7d87b756a099(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80EA7D87B756A099,
        GROUP_NAME,
        "count_rust_b_publish_b_80ea7d87b756a099"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80ea7d87b756a099)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80ea7d87b756a099)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80ea7d87b756a099)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80ea7d87b756a099)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80ea7d87b756a099)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80ea7d87b756a099)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80ea7d87b756a099)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80ea7d87b756a099)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80ea7d87b756a099)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80ea7d87b756a099)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80ea7d87b756a099)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80ea7d87b756a099)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80ea7d87b756a099)]
    fn reference_80ea7d87b756a099(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80ea7d87b756a099"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9dd1075fc6b02514(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9DD1075FC6B02514,
        GROUP_NAME,
        "count_rust_b_kobo_touch_b_9dd1075fc6b02514"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9dd1075fc6b02514)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9dd1075fc6b02514)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9dd1075fc6b02514)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9dd1075fc6b02514)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9dd1075fc6b02514)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9dd1075fc6b02514)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9dd1075fc6b02514)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9dd1075fc6b02514)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9dd1075fc6b02514)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9dd1075fc6b02514)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9dd1075fc6b02514)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9dd1075fc6b02514)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9dd1075fc6b02514)]
    fn rust_9dd1075fc6b02514(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9dd1075fc6b02514"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9dd1075fc6b02514(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9DD1075FC6B02514,
        GROUP_NAME,
        "count_rust_b_kobo_touch_b_9dd1075fc6b02514"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9dd1075fc6b02514)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9dd1075fc6b02514)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9dd1075fc6b02514)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9dd1075fc6b02514)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9dd1075fc6b02514)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9dd1075fc6b02514)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9dd1075fc6b02514)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9dd1075fc6b02514)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9dd1075fc6b02514)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9dd1075fc6b02514)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9dd1075fc6b02514)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9dd1075fc6b02514)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9dd1075fc6b02514)]
    fn reference_9dd1075fc6b02514(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9dd1075fc6b02514"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c0a0ad50de57b300(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C0A0AD50DE57B300,
        GROUP_NAME,
        "count_rust_b_instanceof_b_c0a0ad50de57b300"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c0a0ad50de57b300)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c0a0ad50de57b300)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c0a0ad50de57b300)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c0a0ad50de57b300)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c0a0ad50de57b300)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c0a0ad50de57b300)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c0a0ad50de57b300)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c0a0ad50de57b300)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c0a0ad50de57b300)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c0a0ad50de57b300)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c0a0ad50de57b300)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c0a0ad50de57b300)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c0a0ad50de57b300)]
    fn rust_c0a0ad50de57b300(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c0a0ad50de57b300"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c0a0ad50de57b300(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C0A0AD50DE57B300,
        GROUP_NAME,
        "count_rust_b_instanceof_b_c0a0ad50de57b300"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c0a0ad50de57b300)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c0a0ad50de57b300)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c0a0ad50de57b300)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c0a0ad50de57b300)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c0a0ad50de57b300)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c0a0ad50de57b300)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c0a0ad50de57b300)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c0a0ad50de57b300)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c0a0ad50de57b300)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c0a0ad50de57b300)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c0a0ad50de57b300)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c0a0ad50de57b300)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c0a0ad50de57b300)]
    fn reference_c0a0ad50de57b300(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c0a0ad50de57b300"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4814611d4f602e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E4814611D4F602E1,
        GROUP_NAME,
        "count_rust_b_namespace_b_e4814611d4f602e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e4814611d4f602e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4814611d4f602e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4814611d4f602e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4814611d4f602e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4814611d4f602e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4814611d4f602e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4814611d4f602e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4814611d4f602e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4814611d4f602e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4814611d4f602e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4814611d4f602e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4814611d4f602e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4814611d4f602e1)]
    fn rust_e4814611d4f602e1(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4814611d4f602e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4814611d4f602e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4814611D4F602E1,
        GROUP_NAME,
        "count_rust_b_namespace_b_e4814611d4f602e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4814611d4f602e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4814611d4f602e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4814611d4f602e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4814611d4f602e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4814611d4f602e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4814611d4f602e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4814611d4f602e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4814611d4f602e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4814611d4f602e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4814611d4f602e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4814611d4f602e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4814611d4f602e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4814611d4f602e1)]
    fn reference_e4814611d4f602e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4814611d4f602e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b7cb2dbf9ba96e87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B7CB2DBF9BA96E87,
        GROUP_NAME,
        "count_rust_b_trace_b_b7cb2dbf9ba96e87"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b7cb2dbf9ba96e87)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b7cb2dbf9ba96e87)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b7cb2dbf9ba96e87)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b7cb2dbf9ba96e87)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b7cb2dbf9ba96e87)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b7cb2dbf9ba96e87)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b7cb2dbf9ba96e87)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b7cb2dbf9ba96e87)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b7cb2dbf9ba96e87)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b7cb2dbf9ba96e87)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b7cb2dbf9ba96e87)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b7cb2dbf9ba96e87)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b7cb2dbf9ba96e87)]
    fn rust_b7cb2dbf9ba96e87(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b7cb2dbf9ba96e87"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b7cb2dbf9ba96e87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B7CB2DBF9BA96E87,
        GROUP_NAME,
        "count_rust_b_trace_b_b7cb2dbf9ba96e87"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b7cb2dbf9ba96e87)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b7cb2dbf9ba96e87)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b7cb2dbf9ba96e87)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b7cb2dbf9ba96e87)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b7cb2dbf9ba96e87)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b7cb2dbf9ba96e87)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b7cb2dbf9ba96e87)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b7cb2dbf9ba96e87)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b7cb2dbf9ba96e87)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b7cb2dbf9ba96e87)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b7cb2dbf9ba96e87)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b7cb2dbf9ba96e87)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b7cb2dbf9ba96e87)]
    fn reference_b7cb2dbf9ba96e87(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b7cb2dbf9ba96e87"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0664501eca31ed49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0664501ECA31ED49,
        GROUP_NAME,
        "count_rust_b_default_0664501eca31ed49"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0664501eca31ed49)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0664501eca31ed49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0664501eca31ed49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0664501eca31ed49)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0664501eca31ed49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0664501eca31ed49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0664501eca31ed49)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0664501eca31ed49)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0664501eca31ed49)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0664501eca31ed49)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0664501eca31ed49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0664501eca31ed49)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0664501eca31ed49)]
    fn rust_0664501eca31ed49(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0664501eca31ed49"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0664501eca31ed49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0664501ECA31ED49,
        GROUP_NAME,
        "count_rust_b_default_0664501eca31ed49"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0664501eca31ed49)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0664501eca31ed49)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0664501eca31ed49)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0664501eca31ed49)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0664501eca31ed49)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0664501eca31ed49)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0664501eca31ed49)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0664501eca31ed49)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0664501eca31ed49)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0664501eca31ed49)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0664501eca31ed49)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0664501eca31ed49)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0664501eca31ed49)]
    fn reference_0664501eca31ed49(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0664501eca31ed49"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ff32a1c0b44169c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5FF32A1C0B44169C,
        GROUP_NAME,
        "count_rust_betc_uprgading_mysql_b_5ff32a1c0b44169c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ff32a1c0b44169c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ff32a1c0b44169c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ff32a1c0b44169c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ff32a1c0b44169c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ff32a1c0b44169c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ff32a1c0b44169c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ff32a1c0b44169c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ff32a1c0b44169c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ff32a1c0b44169c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ff32a1c0b44169c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ff32a1c0b44169c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ff32a1c0b44169c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ff32a1c0b44169c)]
    fn rust_5ff32a1c0b44169c(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ff32a1c0b44169c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ff32a1c0b44169c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5FF32A1C0B44169C,
        GROUP_NAME,
        "count_rust_betc_uprgading_mysql_b_5ff32a1c0b44169c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ff32a1c0b44169c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ff32a1c0b44169c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ff32a1c0b44169c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ff32a1c0b44169c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ff32a1c0b44169c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ff32a1c0b44169c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ff32a1c0b44169c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ff32a1c0b44169c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ff32a1c0b44169c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ff32a1c0b44169c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ff32a1c0b44169c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ff32a1c0b44169c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ff32a1c0b44169c)]
    fn reference_5ff32a1c0b44169c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ff32a1c0b44169c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4f20d22dbd8df0c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4F20D22DBD8DF0C7,
        GROUP_NAME,
        "count_rust_betc_rt_config_pm_4f20d22dbd8df0c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4f20d22dbd8df0c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4f20d22dbd8df0c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4f20d22dbd8df0c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4f20d22dbd8df0c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4f20d22dbd8df0c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4f20d22dbd8df0c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4f20d22dbd8df0c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4f20d22dbd8df0c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4f20d22dbd8df0c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4f20d22dbd8df0c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4f20d22dbd8df0c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4f20d22dbd8df0c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4f20d22dbd8df0c7)]
    fn rust_4f20d22dbd8df0c7(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4f20d22dbd8df0c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4f20d22dbd8df0c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4F20D22DBD8DF0C7,
        GROUP_NAME,
        "count_rust_betc_rt_config_pm_4f20d22dbd8df0c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4f20d22dbd8df0c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4f20d22dbd8df0c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4f20d22dbd8df0c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4f20d22dbd8df0c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4f20d22dbd8df0c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4f20d22dbd8df0c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4f20d22dbd8df0c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4f20d22dbd8df0c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4f20d22dbd8df0c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4f20d22dbd8df0c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4f20d22dbd8df0c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4f20d22dbd8df0c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4f20d22dbd8df0c7)]
    fn reference_4f20d22dbd8df0c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4f20d22dbd8df0c7"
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
                criterion::BenchmarkId::new(NATIVE_413ED4366767A72C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_413ed4366767a72c(regime);
                    bencher.iter(|| native_413ed4366767a72c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_413ED4366767A72C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_413ed4366767a72c(regime);
                    bencher.iter(|| rust_413ed4366767a72c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_413ED4366767A72C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_413ed4366767a72c(regime);
                    bencher.iter(|| reference_413ed4366767a72c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_52F664B903B59EBE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_52f664b903b59ebe(regime);
                    bencher.iter(|| native_52f664b903b59ebe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52F664B903B59EBE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52f664b903b59ebe(regime);
                    bencher.iter(|| rust_52f664b903b59ebe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52F664B903B59EBE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52f664b903b59ebe(regime);
                    bencher.iter(|| reference_52f664b903b59ebe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1C83D22FFF3D0E95.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1c83d22fff3d0e95(regime);
                    bencher.iter(|| rust_1c83d22fff3d0e95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1C83D22FFF3D0E95.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1c83d22fff3d0e95(regime);
                    bencher.iter(|| reference_1c83d22fff3d0e95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B50DE2B24C75F4A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b50de2b24c75f4a2(regime);
                    bencher.iter(|| rust_b50de2b24c75f4a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B50DE2B24C75F4A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b50de2b24c75f4a2(regime);
                    bencher.iter(|| reference_b50de2b24c75f4a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C9D2668D2C00CC03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c9d2668d2c00cc03(regime);
                    bencher.iter(|| rust_c9d2668d2c00cc03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C9D2668D2C00CC03.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c9d2668d2c00cc03(regime);
                    bencher.iter(|| reference_c9d2668d2c00cc03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9F294249E5ABCD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9f294249e5abcd6(regime);
                    bencher.iter(|| rust_e9f294249e5abcd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9F294249E5ABCD6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9f294249e5abcd6(regime);
                    bencher.iter(|| reference_e9f294249e5abcd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_64ECB2BC0A37F393.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_64ecb2bc0a37f393(regime);
                    bencher.iter(|| native_64ecb2bc0a37f393(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_64ECB2BC0A37F393.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_64ecb2bc0a37f393(regime);
                    bencher.iter(|| rust_64ecb2bc0a37f393(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_64ECB2BC0A37F393.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_64ecb2bc0a37f393(regime);
                    bencher.iter(|| reference_64ecb2bc0a37f393(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD7FCE5B985023CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd7fce5b985023ca(regime);
                    bencher.iter(|| rust_fd7fce5b985023ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD7FCE5B985023CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd7fce5b985023ca(regime);
                    bencher.iter(|| reference_fd7fce5b985023ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3AFCA15BB841F9D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3afca15bb841f9d2(regime);
                    bencher.iter(|| rust_3afca15bb841f9d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3AFCA15BB841F9D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3afca15bb841f9d2(regime);
                    bencher.iter(|| reference_3afca15bb841f9d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D16BE219D3DB8B00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d16be219d3db8b00(regime);
                    bencher.iter(|| rust_d16be219d3db8b00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D16BE219D3DB8B00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d16be219d3db8b00(regime);
                    bencher.iter(|| reference_d16be219d3db8b00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AFA94CB32334F312.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_afa94cb32334f312(regime);
                    bencher.iter(|| rust_afa94cb32334f312(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AFA94CB32334F312.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_afa94cb32334f312(regime);
                    bencher.iter(|| reference_afa94cb32334f312(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B75CFE5B0521AFF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b75cfe5b0521aff9(regime);
                    bencher.iter(|| rust_b75cfe5b0521aff9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B75CFE5B0521AFF9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b75cfe5b0521aff9(regime);
                    bencher.iter(|| reference_b75cfe5b0521aff9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9A2DFDE7D48D7CC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9a2dfde7d48d7cc7(regime);
                    bencher.iter(|| rust_9a2dfde7d48d7cc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A2DFDE7D48D7CC7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a2dfde7d48d7cc7(regime);
                    bencher.iter(|| reference_9a2dfde7d48d7cc7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_80EA7D87B756A099.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80ea7d87b756a099(regime);
                    bencher.iter(|| rust_80ea7d87b756a099(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80EA7D87B756A099.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80ea7d87b756a099(regime);
                    bencher.iter(|| reference_80ea7d87b756a099(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9DD1075FC6B02514.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9dd1075fc6b02514(regime);
                    bencher.iter(|| rust_9dd1075fc6b02514(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9DD1075FC6B02514.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9dd1075fc6b02514(regime);
                    bencher.iter(|| reference_9dd1075fc6b02514(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C0A0AD50DE57B300.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c0a0ad50de57b300(regime);
                    bencher.iter(|| rust_c0a0ad50de57b300(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C0A0AD50DE57B300.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c0a0ad50de57b300(regime);
                    bencher.iter(|| reference_c0a0ad50de57b300(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4814611D4F602E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4814611d4f602e1(regime);
                    bencher.iter(|| rust_e4814611d4f602e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4814611D4F602E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4814611d4f602e1(regime);
                    bencher.iter(|| reference_e4814611d4f602e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B7CB2DBF9BA96E87.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b7cb2dbf9ba96e87(regime);
                    bencher.iter(|| rust_b7cb2dbf9ba96e87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B7CB2DBF9BA96E87.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b7cb2dbf9ba96e87(regime);
                    bencher.iter(|| reference_b7cb2dbf9ba96e87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0664501ECA31ED49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0664501eca31ed49(regime);
                    bencher.iter(|| rust_0664501eca31ed49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0664501ECA31ED49.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0664501eca31ed49(regime);
                    bencher.iter(|| reference_0664501eca31ed49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5FF32A1C0B44169C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ff32a1c0b44169c(regime);
                    bencher.iter(|| rust_5ff32a1c0b44169c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5FF32A1C0B44169C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ff32a1c0b44169c(regime);
                    bencher.iter(|| reference_5ff32a1c0b44169c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4F20D22DBD8DF0C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4f20d22dbd8df0c7(regime);
                    bencher.iter(|| rust_4f20d22dbd8df0c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4F20D22DBD8DF0C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4f20d22dbd8df0c7(regime);
                    bencher.iter(|| reference_4f20d22dbd8df0c7(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_413ED4366767A72C , RUST_413ED4366767A72C , REFERENCE_413ED4366767A72C , NATIVE_52F664B903B59EBE , RUST_52F664B903B59EBE , REFERENCE_52F664B903B59EBE , RUST_1C83D22FFF3D0E95 , REFERENCE_1C83D22FFF3D0E95 , RUST_B50DE2B24C75F4A2 , REFERENCE_B50DE2B24C75F4A2 , RUST_C9D2668D2C00CC03 , REFERENCE_C9D2668D2C00CC03 , RUST_E9F294249E5ABCD6 , REFERENCE_E9F294249E5ABCD6 , NATIVE_64ECB2BC0A37F393 , RUST_64ECB2BC0A37F393 , REFERENCE_64ECB2BC0A37F393 , RUST_FD7FCE5B985023CA , REFERENCE_FD7FCE5B985023CA , RUST_3AFCA15BB841F9D2 , REFERENCE_3AFCA15BB841F9D2 , RUST_D16BE219D3DB8B00 , REFERENCE_D16BE219D3DB8B00 , RUST_AFA94CB32334F312 , REFERENCE_AFA94CB32334F312 , RUST_B75CFE5B0521AFF9 , REFERENCE_B75CFE5B0521AFF9 , RUST_9A2DFDE7D48D7CC7 , REFERENCE_9A2DFDE7D48D7CC7 , RUST_80EA7D87B756A099 , REFERENCE_80EA7D87B756A099 , RUST_9DD1075FC6B02514 , REFERENCE_9DD1075FC6B02514 , RUST_C0A0AD50DE57B300 , REFERENCE_C0A0AD50DE57B300 , RUST_E4814611D4F602E1 , REFERENCE_E4814611D4F602E1 , RUST_B7CB2DBF9BA96E87 , REFERENCE_B7CB2DBF9BA96E87 , RUST_0664501ECA31ED49 , REFERENCE_0664501ECA31ED49 , RUST_5FF32A1C0B44169C , REFERENCE_5FF32A1C0B44169C , RUST_4F20D22DBD8DF0C7 , REFERENCE_4F20D22DBD8DF0C7] , } , } ,);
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
