//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_class_ascii_anchored_000";
regexity::regex!(Native0, "^((/share/man/)(man[1-8]))", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^((/share/man/)(man[1-8]))", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\A([A-Z])\\|\\z", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\A([A-Z])\\|\\z", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\A[[:alpha:]]", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\A[[:alpha:]]", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^[[:alpha:]$_]", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^[[:alpha:]$_]", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^[0-9a-dfA-DF]", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^[0-9a-dfA-DF]", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\A[ \\t\\r\\n]\\z", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\A[ \\t\\r\\n]\\z", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^[A-Z]:[/\\\\]", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[A-Z]:[/\\\\]", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^[A-Za-z]:[/\\\\]", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[A-Za-z]:[/\\\\]", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^border-(t|r|b|l)$", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^border-(t|r|b|l)$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^\\\\([a-zA-Z])[:|]", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^\\\\([a-zA-Z])[:|]", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^GIF8[79]a", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^GIF8[79]a", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\A \\$[1-9] \\z", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\A \\$[1-9] \\z", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^I should get a non-zero exit(?:\\-| )status$",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^I should get a non-zero exit(?:\\-| )status$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^I should get a zero exit(?:\\-| )status$",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^I should get a zero exit(?:\\-| )status$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^require ['\"]formula['\"]$", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^require ['\"]formula['\"]$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\b([[:upper:]])\\B", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\b([[:upper:]])\\B", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "[.\"']Load\\b", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "[.\"']Load\\b", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
static ENTRIES: [support::Entry; 17usize] = [
    support::Entry {
        local: 0usize,
        index: 8760usize,
        id: "a9b7d515d7cc9984",
        pattern: "^((/share/man/)(man[1-8]))",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/lines.rb",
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
        index: 7029usize,
        id: "b1c783d8b0c97869",
        pattern: "\\A([A-Z])\\|\\z",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/File/Fetch.pm",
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
        index: 7115usize,
        id: "79908a7e1c05721e",
        pattern: "\\A[[:alpha:]]",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activesupport/lib/active_support/inflector/methods.rb",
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
        index: 11223usize,
        id: "90b06b972537f6d0",
        pattern: "^[[:alpha:]$_]",
        engine: "PCRE",
        url: "https://github.com/bitkeeper-scm/bitkeeper/blob/12b5202fbe406c311b62065223947243c37d39b6/src/ndiff.c",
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
        index: 11077usize,
        id: "a7fd568cf5e5925b",
        pattern: "^[0-9a-dfA-DF]",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/JSON/PP.pm",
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
        index: 7093usize,
        id: "a1de47d228dd43e6",
        pattern: "\\A[ \\t\\r\\n]\\z",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/JSON/PP.pm",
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
        index: 11157usize,
        id: "87a60b4db2067ce2",
        pattern: "^[A-Z]:[/\\\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/sebastianbergmann/phpunit/blob/20921d932420dd756331a2cae657b7b528933c4d/src/TextUI/Configuration/Xml/Loader.php",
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
        index: 11197usize,
        id: "978fb340b02a3fd2",
        pattern: "^[A-Za-z]:[/\\\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/GPM/Installer.php",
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
        index: 12404usize,
        id: "0fcdab2510ebd4ab",
        pattern: "^border-(t|r|b|l)$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Tui/Style/TailwindStylesheet.php",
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
        index: 11932usize,
        id: "bdc6be3dd48be118",
        pattern: "^\\\\([a-zA-Z])[:|]",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/URI/file/Win32.pm",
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
        index: 10721usize,
        id: "d4f2caeb8a9bb552",
        pattern: "^GIF8[79]a",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/webshells/WShell_PHP_in_images.yar",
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
        index: 6958usize,
        id: "10883165796de453",
        pattern: "\\A \\$[1-9] \\z",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/RegularExpressions/ProhibitCaptureWithoutTest.pm",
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
        index: 10769usize,
        id: "42034c8d0ce73631",
        pattern: "^I should get a non-zero exit(?:\\-| )status$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 10770usize,
        id: "78bd2d1a2b9965f3",
        pattern: "^I should get a zero exit(?:\\-| )status$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 12829usize,
        id: "1e5d453a639e8d10",
        pattern: "^require ['\"]formula['\"]$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/text.rb",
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
        index: 7653usize,
        id: "6d17ee5e43d82304",
        pattern: "\\b([[:upper:]])\\B",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/gitweb/gitweb.perl",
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
        index: 5452usize,
        id: "1578085badfd2b5c",
        pattern: "[.\"']Load\\b",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
];
mod measurements {
    use super::*;
    fn setup_rust_a9b7d515d7cc9984(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A9B7D515D7CC9984,
        GROUP_NAME,
        "count_rust_share_man_man_1_a9b7d515d7cc9984"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a9b7d515d7cc9984)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a9b7d515d7cc9984)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a9b7d515d7cc9984)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a9b7d515d7cc9984)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a9b7d515d7cc9984)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a9b7d515d7cc9984)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a9b7d515d7cc9984)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a9b7d515d7cc9984)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a9b7d515d7cc9984)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a9b7d515d7cc9984)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a9b7d515d7cc9984)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a9b7d515d7cc9984)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a9b7d515d7cc9984)]
    fn rust_a9b7d515d7cc9984(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a9b7d515d7cc9984"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a9b7d515d7cc9984(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A9B7D515D7CC9984,
        GROUP_NAME,
        "count_rust_share_man_man_1_a9b7d515d7cc9984"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a9b7d515d7cc9984)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a9b7d515d7cc9984)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a9b7d515d7cc9984)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a9b7d515d7cc9984)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a9b7d515d7cc9984)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a9b7d515d7cc9984)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a9b7d515d7cc9984)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a9b7d515d7cc9984)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a9b7d515d7cc9984)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a9b7d515d7cc9984)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a9b7d515d7cc9984)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a9b7d515d7cc9984)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a9b7d515d7cc9984)]
    fn reference_a9b7d515d7cc9984(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a9b7d515d7cc9984"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1c783d8b0c97869(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B1C783D8B0C97869,
        GROUP_NAME,
        "count_rust_a_a_z_z_b1c783d8b0c97869"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b1c783d8b0c97869)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1c783d8b0c97869)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1c783d8b0c97869)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1c783d8b0c97869)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1c783d8b0c97869)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1c783d8b0c97869)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1c783d8b0c97869)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1c783d8b0c97869)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1c783d8b0c97869)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1c783d8b0c97869)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1c783d8b0c97869)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1c783d8b0c97869)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1c783d8b0c97869)]
    fn rust_b1c783d8b0c97869(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1c783d8b0c97869"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1c783d8b0c97869(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1C783D8B0C97869,
        GROUP_NAME,
        "count_rust_a_a_z_z_b1c783d8b0c97869"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1c783d8b0c97869)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1c783d8b0c97869)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1c783d8b0c97869)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1c783d8b0c97869)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1c783d8b0c97869)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1c783d8b0c97869)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1c783d8b0c97869)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1c783d8b0c97869)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1c783d8b0c97869)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1c783d8b0c97869)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1c783d8b0c97869)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1c783d8b0c97869)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1c783d8b0c97869)]
    fn reference_b1c783d8b0c97869(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1c783d8b0c97869"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79908a7e1c05721e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_79908A7E1C05721E,
        GROUP_NAME,
        "count_rust_a_alpha_79908a7e1c05721e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_79908a7e1c05721e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79908a7e1c05721e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79908a7e1c05721e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79908a7e1c05721e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79908a7e1c05721e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79908a7e1c05721e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79908a7e1c05721e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79908a7e1c05721e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79908a7e1c05721e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79908a7e1c05721e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79908a7e1c05721e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79908a7e1c05721e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79908a7e1c05721e)]
    fn rust_79908a7e1c05721e(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79908a7e1c05721e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79908a7e1c05721e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79908A7E1C05721E,
        GROUP_NAME,
        "count_rust_a_alpha_79908a7e1c05721e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79908a7e1c05721e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79908a7e1c05721e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79908a7e1c05721e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79908a7e1c05721e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79908a7e1c05721e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79908a7e1c05721e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79908a7e1c05721e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79908a7e1c05721e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79908a7e1c05721e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79908a7e1c05721e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79908a7e1c05721e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79908a7e1c05721e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79908a7e1c05721e)]
    fn reference_79908a7e1c05721e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79908a7e1c05721e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_90b06b972537f6d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_90B06B972537F6D0, GROUP_NAME, "count_rust_alpha_90b06b972537f6d0")]
    #[bench::empty(args = (0usize), setup = setup_rust_90b06b972537f6d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_90b06b972537f6d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_90b06b972537f6d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_90b06b972537f6d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_90b06b972537f6d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_90b06b972537f6d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_90b06b972537f6d0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_90b06b972537f6d0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_90b06b972537f6d0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_90b06b972537f6d0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_90b06b972537f6d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_90b06b972537f6d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_90b06b972537f6d0)]
    fn rust_90b06b972537f6d0(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_90b06b972537f6d0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_90b06b972537f6d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_90B06B972537F6D0,
        GROUP_NAME,
        "count_rust_alpha_90b06b972537f6d0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_90b06b972537f6d0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_90b06b972537f6d0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_90b06b972537f6d0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_90b06b972537f6d0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_90b06b972537f6d0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_90b06b972537f6d0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_90b06b972537f6d0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_90b06b972537f6d0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_90b06b972537f6d0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_90b06b972537f6d0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_90b06b972537f6d0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_90b06b972537f6d0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_90b06b972537f6d0)]
    fn reference_90b06b972537f6d0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_90b06b972537f6d0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7fd568cf5e5925b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7FD568CF5E5925B,
        GROUP_NAME,
        "count_rust_0_9a_dfa_df_a7fd568cf5e5925b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7fd568cf5e5925b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7fd568cf5e5925b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7fd568cf5e5925b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7fd568cf5e5925b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7fd568cf5e5925b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7fd568cf5e5925b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7fd568cf5e5925b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7fd568cf5e5925b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7fd568cf5e5925b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7fd568cf5e5925b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7fd568cf5e5925b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7fd568cf5e5925b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7fd568cf5e5925b)]
    fn rust_a7fd568cf5e5925b(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7fd568cf5e5925b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7fd568cf5e5925b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7FD568CF5E5925B,
        GROUP_NAME,
        "count_rust_0_9a_dfa_df_a7fd568cf5e5925b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7fd568cf5e5925b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7fd568cf5e5925b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7fd568cf5e5925b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7fd568cf5e5925b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7fd568cf5e5925b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7fd568cf5e5925b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7fd568cf5e5925b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7fd568cf5e5925b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7fd568cf5e5925b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7fd568cf5e5925b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7fd568cf5e5925b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7fd568cf5e5925b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7fd568cf5e5925b)]
    fn reference_a7fd568cf5e5925b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7fd568cf5e5925b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a1de47d228dd43e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A1DE47D228DD43E6,
        GROUP_NAME,
        "count_rust_a_t_r_n_a1de47d228dd43e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a1de47d228dd43e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a1de47d228dd43e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a1de47d228dd43e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a1de47d228dd43e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a1de47d228dd43e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a1de47d228dd43e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a1de47d228dd43e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a1de47d228dd43e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a1de47d228dd43e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a1de47d228dd43e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a1de47d228dd43e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a1de47d228dd43e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a1de47d228dd43e6)]
    fn rust_a1de47d228dd43e6(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a1de47d228dd43e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a1de47d228dd43e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A1DE47D228DD43E6,
        GROUP_NAME,
        "count_rust_a_t_r_n_a1de47d228dd43e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a1de47d228dd43e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a1de47d228dd43e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a1de47d228dd43e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a1de47d228dd43e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a1de47d228dd43e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a1de47d228dd43e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a1de47d228dd43e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a1de47d228dd43e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a1de47d228dd43e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a1de47d228dd43e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a1de47d228dd43e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a1de47d228dd43e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a1de47d228dd43e6)]
    fn reference_a1de47d228dd43e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a1de47d228dd43e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_87a60b4db2067ce2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_87A60B4DB2067CE2, GROUP_NAME, "count_rust_a_z_87a60b4db2067ce2")]
    #[bench::empty(args = (0usize), setup = setup_rust_87a60b4db2067ce2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_87a60b4db2067ce2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_87a60b4db2067ce2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_87a60b4db2067ce2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_87a60b4db2067ce2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_87a60b4db2067ce2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_87a60b4db2067ce2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_87a60b4db2067ce2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_87a60b4db2067ce2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_87a60b4db2067ce2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_87a60b4db2067ce2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_87a60b4db2067ce2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_87a60b4db2067ce2)]
    fn rust_87a60b4db2067ce2(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_87a60b4db2067ce2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_87a60b4db2067ce2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_87A60B4DB2067CE2,
        GROUP_NAME,
        "count_rust_a_z_87a60b4db2067ce2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_87a60b4db2067ce2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_87a60b4db2067ce2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_87a60b4db2067ce2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_87a60b4db2067ce2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_87a60b4db2067ce2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_87a60b4db2067ce2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_87a60b4db2067ce2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_87a60b4db2067ce2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_87a60b4db2067ce2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_87a60b4db2067ce2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_87a60b4db2067ce2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_87a60b4db2067ce2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_87a60b4db2067ce2)]
    fn reference_87a60b4db2067ce2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_87a60b4db2067ce2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_978fb340b02a3fd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_978FB340B02A3FD2,
        GROUP_NAME,
        "count_rust_a_za_z_978fb340b02a3fd2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_978fb340b02a3fd2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_978fb340b02a3fd2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_978fb340b02a3fd2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_978fb340b02a3fd2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_978fb340b02a3fd2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_978fb340b02a3fd2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_978fb340b02a3fd2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_978fb340b02a3fd2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_978fb340b02a3fd2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_978fb340b02a3fd2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_978fb340b02a3fd2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_978fb340b02a3fd2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_978fb340b02a3fd2)]
    fn rust_978fb340b02a3fd2(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_978fb340b02a3fd2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_978fb340b02a3fd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_978FB340B02A3FD2,
        GROUP_NAME,
        "count_rust_a_za_z_978fb340b02a3fd2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_978fb340b02a3fd2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_978fb340b02a3fd2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_978fb340b02a3fd2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_978fb340b02a3fd2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_978fb340b02a3fd2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_978fb340b02a3fd2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_978fb340b02a3fd2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_978fb340b02a3fd2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_978fb340b02a3fd2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_978fb340b02a3fd2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_978fb340b02a3fd2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_978fb340b02a3fd2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_978fb340b02a3fd2)]
    fn reference_978fb340b02a3fd2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_978fb340b02a3fd2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0fcdab2510ebd4ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0FCDAB2510EBD4AB,
        GROUP_NAME,
        "count_pcre_border_t_r_b_0fcdab2510ebd4ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0fcdab2510ebd4ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0fcdab2510ebd4ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0fcdab2510ebd4ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0fcdab2510ebd4ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0fcdab2510ebd4ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0fcdab2510ebd4ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0fcdab2510ebd4ab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0fcdab2510ebd4ab)]
    #[bench::space_run(args = (8usize), setup = setup_native_0fcdab2510ebd4ab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0fcdab2510ebd4ab)]
    #[bench::alternating(args = (10usize), setup = setup_native_0fcdab2510ebd4ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0fcdab2510ebd4ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0fcdab2510ebd4ab)]
    fn native_0fcdab2510ebd4ab(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0fcdab2510ebd4ab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0fcdab2510ebd4ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0FCDAB2510EBD4AB,
        GROUP_NAME,
        "count_rust_border_t_r_b_0fcdab2510ebd4ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0fcdab2510ebd4ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0fcdab2510ebd4ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0fcdab2510ebd4ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0fcdab2510ebd4ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0fcdab2510ebd4ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0fcdab2510ebd4ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0fcdab2510ebd4ab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0fcdab2510ebd4ab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0fcdab2510ebd4ab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0fcdab2510ebd4ab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0fcdab2510ebd4ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0fcdab2510ebd4ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0fcdab2510ebd4ab)]
    fn rust_0fcdab2510ebd4ab(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0fcdab2510ebd4ab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0fcdab2510ebd4ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0FCDAB2510EBD4AB,
        GROUP_NAME,
        "count_rust_border_t_r_b_0fcdab2510ebd4ab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0fcdab2510ebd4ab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0fcdab2510ebd4ab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0fcdab2510ebd4ab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0fcdab2510ebd4ab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0fcdab2510ebd4ab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0fcdab2510ebd4ab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0fcdab2510ebd4ab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0fcdab2510ebd4ab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0fcdab2510ebd4ab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0fcdab2510ebd4ab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0fcdab2510ebd4ab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0fcdab2510ebd4ab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0fcdab2510ebd4ab)]
    fn reference_0fcdab2510ebd4ab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0fcdab2510ebd4ab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bdc6be3dd48be118(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BDC6BE3DD48BE118,
        GROUP_NAME,
        "count_rust_a_za_z_bdc6be3dd48be118"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bdc6be3dd48be118)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bdc6be3dd48be118)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bdc6be3dd48be118)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bdc6be3dd48be118)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bdc6be3dd48be118)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bdc6be3dd48be118)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bdc6be3dd48be118)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bdc6be3dd48be118)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bdc6be3dd48be118)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bdc6be3dd48be118)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bdc6be3dd48be118)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bdc6be3dd48be118)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bdc6be3dd48be118)]
    fn rust_bdc6be3dd48be118(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bdc6be3dd48be118"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bdc6be3dd48be118(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BDC6BE3DD48BE118,
        GROUP_NAME,
        "count_rust_a_za_z_bdc6be3dd48be118"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bdc6be3dd48be118)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bdc6be3dd48be118)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bdc6be3dd48be118)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bdc6be3dd48be118)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bdc6be3dd48be118)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bdc6be3dd48be118)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bdc6be3dd48be118)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bdc6be3dd48be118)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bdc6be3dd48be118)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bdc6be3dd48be118)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bdc6be3dd48be118)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bdc6be3dd48be118)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bdc6be3dd48be118)]
    fn reference_bdc6be3dd48be118(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bdc6be3dd48be118"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d4f2caeb8a9bb552(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D4F2CAEB8A9BB552,
        GROUP_NAME,
        "count_rust_gif8_79_a_d4f2caeb8a9bb552"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d4f2caeb8a9bb552)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d4f2caeb8a9bb552)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d4f2caeb8a9bb552)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d4f2caeb8a9bb552)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d4f2caeb8a9bb552)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d4f2caeb8a9bb552)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d4f2caeb8a9bb552)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d4f2caeb8a9bb552)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d4f2caeb8a9bb552)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d4f2caeb8a9bb552)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d4f2caeb8a9bb552)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d4f2caeb8a9bb552)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d4f2caeb8a9bb552)]
    fn rust_d4f2caeb8a9bb552(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d4f2caeb8a9bb552"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d4f2caeb8a9bb552(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D4F2CAEB8A9BB552,
        GROUP_NAME,
        "count_rust_gif8_79_a_d4f2caeb8a9bb552"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d4f2caeb8a9bb552)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d4f2caeb8a9bb552)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d4f2caeb8a9bb552)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d4f2caeb8a9bb552)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d4f2caeb8a9bb552)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d4f2caeb8a9bb552)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d4f2caeb8a9bb552)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d4f2caeb8a9bb552)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d4f2caeb8a9bb552)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d4f2caeb8a9bb552)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d4f2caeb8a9bb552)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d4f2caeb8a9bb552)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d4f2caeb8a9bb552)]
    fn reference_d4f2caeb8a9bb552(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d4f2caeb8a9bb552"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_10883165796de453(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_10883165796DE453,
        GROUP_NAME,
        "count_rust_a_1_9_z_10883165796de453"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_10883165796de453)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_10883165796de453)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_10883165796de453)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_10883165796de453)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_10883165796de453)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_10883165796de453)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_10883165796de453)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_10883165796de453)]
    #[bench::space_run(args = (8usize), setup = setup_rust_10883165796de453)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_10883165796de453)]
    #[bench::alternating(args = (10usize), setup = setup_rust_10883165796de453)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_10883165796de453)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_10883165796de453)]
    fn rust_10883165796de453(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_10883165796de453"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_10883165796de453(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_10883165796DE453,
        GROUP_NAME,
        "count_rust_a_1_9_z_10883165796de453"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_10883165796de453)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_10883165796de453)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_10883165796de453)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_10883165796de453)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_10883165796de453)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_10883165796de453)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_10883165796de453)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_10883165796de453)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_10883165796de453)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_10883165796de453)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_10883165796de453)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_10883165796de453)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_10883165796de453)]
    fn reference_10883165796de453(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_10883165796de453"
        );
        std::hint::black_box(result)
    }
    fn setup_native_42034c8d0ce73631(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_42034C8D0CE73631,
        GROUP_NAME,
        "count_pcre_i_should_get_a_42034c8d0ce73631"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_42034c8d0ce73631)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_42034c8d0ce73631)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_42034c8d0ce73631)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_42034c8d0ce73631)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_42034c8d0ce73631)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_42034c8d0ce73631)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_42034c8d0ce73631)]
    #[bench::zero_run(args = (7usize), setup = setup_native_42034c8d0ce73631)]
    #[bench::space_run(args = (8usize), setup = setup_native_42034c8d0ce73631)]
    #[bench::newline_run(args = (9usize), setup = setup_native_42034c8d0ce73631)]
    #[bench::alternating(args = (10usize), setup = setup_native_42034c8d0ce73631)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_42034c8d0ce73631)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_42034c8d0ce73631)]
    fn native_42034c8d0ce73631(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_42034c8d0ce73631"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_42034c8d0ce73631(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_42034C8D0CE73631,
        GROUP_NAME,
        "count_rust_i_should_get_a_42034c8d0ce73631"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_42034c8d0ce73631)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_42034c8d0ce73631)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_42034c8d0ce73631)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_42034c8d0ce73631)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_42034c8d0ce73631)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_42034c8d0ce73631)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_42034c8d0ce73631)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_42034c8d0ce73631)]
    #[bench::space_run(args = (8usize), setup = setup_rust_42034c8d0ce73631)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_42034c8d0ce73631)]
    #[bench::alternating(args = (10usize), setup = setup_rust_42034c8d0ce73631)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_42034c8d0ce73631)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_42034c8d0ce73631)]
    fn rust_42034c8d0ce73631(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_42034c8d0ce73631"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_42034c8d0ce73631(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_42034C8D0CE73631,
        GROUP_NAME,
        "count_rust_i_should_get_a_42034c8d0ce73631"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_42034c8d0ce73631)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_42034c8d0ce73631)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_42034c8d0ce73631)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_42034c8d0ce73631)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_42034c8d0ce73631)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_42034c8d0ce73631)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_42034c8d0ce73631)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_42034c8d0ce73631)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_42034c8d0ce73631)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_42034c8d0ce73631)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_42034c8d0ce73631)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_42034c8d0ce73631)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_42034c8d0ce73631)]
    fn reference_42034c8d0ce73631(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_42034c8d0ce73631"
        );
        std::hint::black_box(result)
    }
    fn setup_native_78bd2d1a2b9965f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_78BD2D1A2B9965F3,
        GROUP_NAME,
        "count_pcre_i_should_get_a_78bd2d1a2b9965f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_78bd2d1a2b9965f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_78bd2d1a2b9965f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_78bd2d1a2b9965f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_78bd2d1a2b9965f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_78bd2d1a2b9965f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_78bd2d1a2b9965f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_78bd2d1a2b9965f3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_78bd2d1a2b9965f3)]
    #[bench::space_run(args = (8usize), setup = setup_native_78bd2d1a2b9965f3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_78bd2d1a2b9965f3)]
    #[bench::alternating(args = (10usize), setup = setup_native_78bd2d1a2b9965f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_78bd2d1a2b9965f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_78bd2d1a2b9965f3)]
    fn native_78bd2d1a2b9965f3(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_78bd2d1a2b9965f3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78bd2d1a2b9965f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_78BD2D1A2B9965F3,
        GROUP_NAME,
        "count_rust_i_should_get_a_78bd2d1a2b9965f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_78bd2d1a2b9965f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78bd2d1a2b9965f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78bd2d1a2b9965f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78bd2d1a2b9965f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78bd2d1a2b9965f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78bd2d1a2b9965f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78bd2d1a2b9965f3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78bd2d1a2b9965f3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78bd2d1a2b9965f3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78bd2d1a2b9965f3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78bd2d1a2b9965f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78bd2d1a2b9965f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78bd2d1a2b9965f3)]
    fn rust_78bd2d1a2b9965f3(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78bd2d1a2b9965f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78bd2d1a2b9965f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78BD2D1A2B9965F3,
        GROUP_NAME,
        "count_rust_i_should_get_a_78bd2d1a2b9965f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78bd2d1a2b9965f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78bd2d1a2b9965f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78bd2d1a2b9965f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78bd2d1a2b9965f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78bd2d1a2b9965f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78bd2d1a2b9965f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78bd2d1a2b9965f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78bd2d1a2b9965f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78bd2d1a2b9965f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78bd2d1a2b9965f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78bd2d1a2b9965f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78bd2d1a2b9965f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78bd2d1a2b9965f3)]
    fn reference_78bd2d1a2b9965f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78bd2d1a2b9965f3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1e5d453a639e8d10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1E5D453A639E8D10,
        GROUP_NAME,
        "count_pcre_require_formula_1e5d453a639e8d10"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1e5d453a639e8d10)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1e5d453a639e8d10)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1e5d453a639e8d10)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1e5d453a639e8d10)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1e5d453a639e8d10)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1e5d453a639e8d10)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1e5d453a639e8d10)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1e5d453a639e8d10)]
    #[bench::space_run(args = (8usize), setup = setup_native_1e5d453a639e8d10)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1e5d453a639e8d10)]
    #[bench::alternating(args = (10usize), setup = setup_native_1e5d453a639e8d10)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1e5d453a639e8d10)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1e5d453a639e8d10)]
    fn native_1e5d453a639e8d10(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1e5d453a639e8d10"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e5d453a639e8d10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E5D453A639E8D10,
        GROUP_NAME,
        "count_rust_require_formula_1e5d453a639e8d10"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e5d453a639e8d10)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e5d453a639e8d10)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e5d453a639e8d10)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e5d453a639e8d10)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e5d453a639e8d10)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e5d453a639e8d10)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e5d453a639e8d10)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e5d453a639e8d10)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e5d453a639e8d10)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e5d453a639e8d10)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e5d453a639e8d10)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e5d453a639e8d10)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e5d453a639e8d10)]
    fn rust_1e5d453a639e8d10(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e5d453a639e8d10"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e5d453a639e8d10(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E5D453A639E8D10,
        GROUP_NAME,
        "count_rust_require_formula_1e5d453a639e8d10"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e5d453a639e8d10)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e5d453a639e8d10)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e5d453a639e8d10)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e5d453a639e8d10)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e5d453a639e8d10)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e5d453a639e8d10)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e5d453a639e8d10)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e5d453a639e8d10)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e5d453a639e8d10)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e5d453a639e8d10)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e5d453a639e8d10)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e5d453a639e8d10)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e5d453a639e8d10)]
    fn reference_1e5d453a639e8d10(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e5d453a639e8d10"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6d17ee5e43d82304(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6D17EE5E43D82304,
        GROUP_NAME,
        "count_rust_b_upper_b_6d17ee5e43d82304"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6d17ee5e43d82304)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6d17ee5e43d82304)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6d17ee5e43d82304)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6d17ee5e43d82304)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6d17ee5e43d82304)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6d17ee5e43d82304)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6d17ee5e43d82304)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6d17ee5e43d82304)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6d17ee5e43d82304)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6d17ee5e43d82304)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6d17ee5e43d82304)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6d17ee5e43d82304)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6d17ee5e43d82304)]
    fn rust_6d17ee5e43d82304(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6d17ee5e43d82304"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6d17ee5e43d82304(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6D17EE5E43D82304,
        GROUP_NAME,
        "count_rust_b_upper_b_6d17ee5e43d82304"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6d17ee5e43d82304)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6d17ee5e43d82304)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6d17ee5e43d82304)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6d17ee5e43d82304)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6d17ee5e43d82304)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6d17ee5e43d82304)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6d17ee5e43d82304)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6d17ee5e43d82304)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6d17ee5e43d82304)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6d17ee5e43d82304)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6d17ee5e43d82304)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6d17ee5e43d82304)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6d17ee5e43d82304)]
    fn reference_6d17ee5e43d82304(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6d17ee5e43d82304"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1578085badfd2b5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1578085BADFD2B5C,
        GROUP_NAME,
        "count_rust_load_b_1578085badfd2b5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1578085badfd2b5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1578085badfd2b5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1578085badfd2b5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1578085badfd2b5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1578085badfd2b5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1578085badfd2b5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1578085badfd2b5c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1578085badfd2b5c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1578085badfd2b5c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1578085badfd2b5c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1578085badfd2b5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1578085badfd2b5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1578085badfd2b5c)]
    fn rust_1578085badfd2b5c(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1578085badfd2b5c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1578085badfd2b5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1578085BADFD2B5C,
        GROUP_NAME,
        "count_rust_load_b_1578085badfd2b5c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1578085badfd2b5c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1578085badfd2b5c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1578085badfd2b5c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1578085badfd2b5c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1578085badfd2b5c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1578085badfd2b5c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1578085badfd2b5c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1578085badfd2b5c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1578085badfd2b5c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1578085badfd2b5c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1578085badfd2b5c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1578085badfd2b5c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1578085badfd2b5c)]
    fn reference_1578085badfd2b5c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1578085badfd2b5c"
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
                criterion::BenchmarkId::new(RUST_A9B7D515D7CC9984.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a9b7d515d7cc9984(regime);
                    bencher.iter(|| rust_a9b7d515d7cc9984(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A9B7D515D7CC9984.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a9b7d515d7cc9984(regime);
                    bencher.iter(|| reference_a9b7d515d7cc9984(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1C783D8B0C97869.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1c783d8b0c97869(regime);
                    bencher.iter(|| rust_b1c783d8b0c97869(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1C783D8B0C97869.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1c783d8b0c97869(regime);
                    bencher.iter(|| reference_b1c783d8b0c97869(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79908A7E1C05721E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79908a7e1c05721e(regime);
                    bencher.iter(|| rust_79908a7e1c05721e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79908A7E1C05721E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79908a7e1c05721e(regime);
                    bencher.iter(|| reference_79908a7e1c05721e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_90B06B972537F6D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_90b06b972537f6d0(regime);
                    bencher.iter(|| rust_90b06b972537f6d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_90B06B972537F6D0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_90b06b972537f6d0(regime);
                    bencher.iter(|| reference_90b06b972537f6d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7FD568CF5E5925B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7fd568cf5e5925b(regime);
                    bencher.iter(|| rust_a7fd568cf5e5925b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7FD568CF5E5925B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7fd568cf5e5925b(regime);
                    bencher.iter(|| reference_a7fd568cf5e5925b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A1DE47D228DD43E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a1de47d228dd43e6(regime);
                    bencher.iter(|| rust_a1de47d228dd43e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A1DE47D228DD43E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a1de47d228dd43e6(regime);
                    bencher.iter(|| reference_a1de47d228dd43e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_87A60B4DB2067CE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_87a60b4db2067ce2(regime);
                    bencher.iter(|| rust_87a60b4db2067ce2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_87A60B4DB2067CE2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_87a60b4db2067ce2(regime);
                    bencher.iter(|| reference_87a60b4db2067ce2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_978FB340B02A3FD2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_978fb340b02a3fd2(regime);
                    bencher.iter(|| rust_978fb340b02a3fd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_978FB340B02A3FD2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_978fb340b02a3fd2(regime);
                    bencher.iter(|| reference_978fb340b02a3fd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0FCDAB2510EBD4AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0fcdab2510ebd4ab(regime);
                    bencher.iter(|| native_0fcdab2510ebd4ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0FCDAB2510EBD4AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0fcdab2510ebd4ab(regime);
                    bencher.iter(|| rust_0fcdab2510ebd4ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0FCDAB2510EBD4AB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0fcdab2510ebd4ab(regime);
                    bencher.iter(|| reference_0fcdab2510ebd4ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BDC6BE3DD48BE118.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bdc6be3dd48be118(regime);
                    bencher.iter(|| rust_bdc6be3dd48be118(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BDC6BE3DD48BE118.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bdc6be3dd48be118(regime);
                    bencher.iter(|| reference_bdc6be3dd48be118(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D4F2CAEB8A9BB552.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d4f2caeb8a9bb552(regime);
                    bencher.iter(|| rust_d4f2caeb8a9bb552(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D4F2CAEB8A9BB552.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d4f2caeb8a9bb552(regime);
                    bencher.iter(|| reference_d4f2caeb8a9bb552(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_10883165796DE453.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_10883165796de453(regime);
                    bencher.iter(|| rust_10883165796de453(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_10883165796DE453.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_10883165796de453(regime);
                    bencher.iter(|| reference_10883165796de453(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_42034C8D0CE73631.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_42034c8d0ce73631(regime);
                    bencher.iter(|| native_42034c8d0ce73631(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_42034C8D0CE73631.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_42034c8d0ce73631(regime);
                    bencher.iter(|| rust_42034c8d0ce73631(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_42034C8D0CE73631.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_42034c8d0ce73631(regime);
                    bencher.iter(|| reference_42034c8d0ce73631(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_78BD2D1A2B9965F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_78bd2d1a2b9965f3(regime);
                    bencher.iter(|| native_78bd2d1a2b9965f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78BD2D1A2B9965F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78bd2d1a2b9965f3(regime);
                    bencher.iter(|| rust_78bd2d1a2b9965f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78BD2D1A2B9965F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78bd2d1a2b9965f3(regime);
                    bencher.iter(|| reference_78bd2d1a2b9965f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1E5D453A639E8D10.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1e5d453a639e8d10(regime);
                    bencher.iter(|| native_1e5d453a639e8d10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E5D453A639E8D10.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e5d453a639e8d10(regime);
                    bencher.iter(|| rust_1e5d453a639e8d10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E5D453A639E8D10.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e5d453a639e8d10(regime);
                    bencher.iter(|| reference_1e5d453a639e8d10(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6D17EE5E43D82304.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6d17ee5e43d82304(regime);
                    bencher.iter(|| rust_6d17ee5e43d82304(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6D17EE5E43D82304.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6d17ee5e43d82304(regime);
                    bencher.iter(|| reference_6d17ee5e43d82304(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1578085BADFD2B5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1578085badfd2b5c(regime);
                    bencher.iter(|| rust_1578085badfd2b5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1578085BADFD2B5C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1578085badfd2b5c(regime);
                    bencher.iter(|| reference_1578085badfd2b5c(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_A9B7D515D7CC9984 , REFERENCE_A9B7D515D7CC9984 , RUST_B1C783D8B0C97869 , REFERENCE_B1C783D8B0C97869 , RUST_79908A7E1C05721E , REFERENCE_79908A7E1C05721E , RUST_90B06B972537F6D0 , REFERENCE_90B06B972537F6D0 , RUST_A7FD568CF5E5925B , REFERENCE_A7FD568CF5E5925B , RUST_A1DE47D228DD43E6 , REFERENCE_A1DE47D228DD43E6 , RUST_87A60B4DB2067CE2 , REFERENCE_87A60B4DB2067CE2 , RUST_978FB340B02A3FD2 , REFERENCE_978FB340B02A3FD2 , NATIVE_0FCDAB2510EBD4AB , RUST_0FCDAB2510EBD4AB , REFERENCE_0FCDAB2510EBD4AB , RUST_BDC6BE3DD48BE118 , REFERENCE_BDC6BE3DD48BE118 , RUST_D4F2CAEB8A9BB552 , REFERENCE_D4F2CAEB8A9BB552 , RUST_10883165796DE453 , REFERENCE_10883165796DE453 , NATIVE_42034C8D0CE73631 , RUST_42034C8D0CE73631 , REFERENCE_42034C8D0CE73631 , NATIVE_78BD2D1A2B9965F3 , RUST_78BD2D1A2B9965F3 , REFERENCE_78BD2D1A2B9965F3 , NATIVE_1E5D453A639E8D10 , RUST_1E5D453A639E8D10 , REFERENCE_1E5D453A639E8D10 , RUST_6D17EE5E43D82304 , REFERENCE_6D17EE5E43D82304 , RUST_1578085BADFD2B5C , REFERENCE_1578085BADFD2B5C] , } , } ,);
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
