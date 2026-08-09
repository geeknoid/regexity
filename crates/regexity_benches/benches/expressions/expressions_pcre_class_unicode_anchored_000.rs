//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_class_unicode_anchored_000";
regexity::regex!(Native0, "$[a-z].DownloadFile\\(\"http:", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "$[a-z].DownloadFile\\(\"http:", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "$[a-z]=new-object net.webclient", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "$[a-z]=new-object net.webclient", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^([12][90]\\d\\d)([01]\\d)([0123]\\d)$",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^([12][90]\\d\\d)([01]\\d)([0123]\\d)$",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^(\\d\\.\\d\\d\\d)", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^(\\d\\.\\d\\d\\d)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^(\\p{Ll}|\\P{L})", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^(\\p{Ll}|\\P{L})", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^[a-zA-Z_\\x80-\\xff]", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^[a-zA-Z_\\x80-\\xff]", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^[a-zA-Z_\\x7f-\\xff]", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[a-zA-Z_\\x7f-\\xff]", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^[a-zA-Z0-9_\\x80-\\xff]$", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[a-zA-Z0-9_\\x80-\\xff]$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^<style[\\s>]", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^<style[\\s>]", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^<script[\\s>]", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^<script[\\s>]", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^letter-probability\\smatrix", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^letter-probability\\smatrix", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(?i:\\bvalues\\b)", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(?i:\\bvalues\\b)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\beval\\s", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\beval\\s", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\bexecute\\s[\\w\"]", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\bexecute\\s[\\w\"]", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\.(inc.php)$", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\.(inc.php)$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
static ENTRIES: [support::Entry; 15usize] = [
    support::Entry {
        local: 0usize,
        index: 340usize,
        id: "6089e5fa8b745a7d",
        pattern: "$[a-z].DownloadFile\\(\"http:",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_powershell_susp.yar",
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
        index: 341usize,
        id: "79bba7c39493dfe4",
        pattern: "$[a-z]=new-object net.webclient",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_powershell_susp.yar",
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
        index: 9694usize,
        id: "6e779025bfb81c51",
        pattern: "^([12][90]\\d\\d)([01]\\d)([0123]\\d)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_vcard.php",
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
        index: 9996usize,
        id: "b2962f903c6b8b78",
        pattern: "^(\\d\\.\\d\\d\\d)",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/build/preprocessor",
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
        index: 10022usize,
        id: "622146838ac8b2a8",
        pattern: "^(\\p{Ll}|\\P{L})",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Standards/Squiz/Sniffs/Commenting/FunctionCommentSniff.php",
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
        index: 11602usize,
        id: "161e36548f8c9569",
        pattern: "^[a-zA-Z_\\x80-\\xff]",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Tokenizers/PHP.php",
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
        index: 11599usize,
        id: "25f7e27789398824",
        pattern: "^[a-zA-Z_\\x7f-\\xff]",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/DependencyInjection/Attribute/Target.php",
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
        index: 11537usize,
        id: "70df682c78867af9",
        pattern: "^[a-zA-Z0-9_\\x80-\\xff]$",
        engine: "PHP PCRE2",
        url: "https://github.com/nikic/PHP-Parser/blob/1aa08bf07171e5237490f05e9db648f50abfce0a/lib/PhpParser/PrettyPrinterAbstract.php",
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
        index: 10602usize,
        id: "aa5c751559fe7349",
        pattern: "^<style[\\s>]",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 10599usize,
        id: "fc6a024767ac50c1",
        pattern: "^<script[\\s>]",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 12694usize,
        id: "60dfd50b202f59ef",
        pattern: "^letter-probability\\smatrix",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Matrix/PSM/IO/meme.pm",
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
        index: 1608usize,
        id: "339395cc2ee7c1a4",
        pattern: "(?i:\\bvalues\\b)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/asg017/sqlite-vec/blob/04d28bd21773981e2d266bbf6aa4efbd011eb4f6/site/sqlite.tmlanguage.json",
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
        index: 7900usize,
        id: "1a6f676c383c4cb4",
        pattern: "\\beval\\s",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7906usize,
        id: "57bf18c096fac1f8",
        pattern: "\\bexecute\\s[\\w\"]",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 6646usize,
        id: "11c59fb589ad6cf4",
        pattern: "\\.(inc.php)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_config.php",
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
];
mod measurements {
    use super::*;
    fn setup_native_6089e5fa8b745a7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6089E5FA8B745A7D,
        GROUP_NAME,
        "count_pcre_a_z_downloadfile_http_6089e5fa8b745a7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6089e5fa8b745a7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6089e5fa8b745a7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6089e5fa8b745a7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6089e5fa8b745a7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6089e5fa8b745a7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6089e5fa8b745a7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6089e5fa8b745a7d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6089e5fa8b745a7d)]
    #[bench::space_run(args = (8usize), setup = setup_native_6089e5fa8b745a7d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6089e5fa8b745a7d)]
    #[bench::alternating(args = (10usize), setup = setup_native_6089e5fa8b745a7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6089e5fa8b745a7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6089e5fa8b745a7d)]
    fn native_6089e5fa8b745a7d(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6089e5fa8b745a7d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6089e5fa8b745a7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6089E5FA8B745A7D,
        GROUP_NAME,
        "count_rust_a_z_downloadfile_http_6089e5fa8b745a7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6089e5fa8b745a7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6089e5fa8b745a7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6089e5fa8b745a7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6089e5fa8b745a7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6089e5fa8b745a7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6089e5fa8b745a7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6089e5fa8b745a7d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6089e5fa8b745a7d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6089e5fa8b745a7d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6089e5fa8b745a7d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6089e5fa8b745a7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6089e5fa8b745a7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6089e5fa8b745a7d)]
    fn rust_6089e5fa8b745a7d(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6089e5fa8b745a7d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6089e5fa8b745a7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6089E5FA8B745A7D,
        GROUP_NAME,
        "count_rust_a_z_downloadfile_http_6089e5fa8b745a7d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6089e5fa8b745a7d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6089e5fa8b745a7d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6089e5fa8b745a7d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6089e5fa8b745a7d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6089e5fa8b745a7d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6089e5fa8b745a7d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6089e5fa8b745a7d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6089e5fa8b745a7d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6089e5fa8b745a7d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6089e5fa8b745a7d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6089e5fa8b745a7d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6089e5fa8b745a7d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6089e5fa8b745a7d)]
    fn reference_6089e5fa8b745a7d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6089e5fa8b745a7d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_79bba7c39493dfe4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_79BBA7C39493DFE4,
        GROUP_NAME,
        "count_pcre_a_z_new_object_79bba7c39493dfe4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_79bba7c39493dfe4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_79bba7c39493dfe4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_79bba7c39493dfe4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_79bba7c39493dfe4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_79bba7c39493dfe4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_79bba7c39493dfe4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_79bba7c39493dfe4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_79bba7c39493dfe4)]
    #[bench::space_run(args = (8usize), setup = setup_native_79bba7c39493dfe4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_79bba7c39493dfe4)]
    #[bench::alternating(args = (10usize), setup = setup_native_79bba7c39493dfe4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_79bba7c39493dfe4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_79bba7c39493dfe4)]
    fn native_79bba7c39493dfe4(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_79bba7c39493dfe4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79bba7c39493dfe4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_79BBA7C39493DFE4,
        GROUP_NAME,
        "count_rust_a_z_new_object_79bba7c39493dfe4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_79bba7c39493dfe4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79bba7c39493dfe4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79bba7c39493dfe4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79bba7c39493dfe4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79bba7c39493dfe4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79bba7c39493dfe4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79bba7c39493dfe4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79bba7c39493dfe4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79bba7c39493dfe4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79bba7c39493dfe4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79bba7c39493dfe4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79bba7c39493dfe4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79bba7c39493dfe4)]
    fn rust_79bba7c39493dfe4(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79bba7c39493dfe4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79bba7c39493dfe4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79BBA7C39493DFE4,
        GROUP_NAME,
        "count_rust_a_z_new_object_79bba7c39493dfe4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79bba7c39493dfe4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79bba7c39493dfe4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79bba7c39493dfe4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79bba7c39493dfe4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79bba7c39493dfe4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79bba7c39493dfe4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79bba7c39493dfe4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79bba7c39493dfe4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79bba7c39493dfe4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79bba7c39493dfe4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79bba7c39493dfe4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79bba7c39493dfe4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79bba7c39493dfe4)]
    fn reference_79bba7c39493dfe4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79bba7c39493dfe4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6e779025bfb81c51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6E779025BFB81C51,
        GROUP_NAME,
        "count_pcre_12_90_d_d_6e779025bfb81c51"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6e779025bfb81c51)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6e779025bfb81c51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6e779025bfb81c51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6e779025bfb81c51)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6e779025bfb81c51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6e779025bfb81c51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6e779025bfb81c51)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6e779025bfb81c51)]
    #[bench::space_run(args = (8usize), setup = setup_native_6e779025bfb81c51)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6e779025bfb81c51)]
    #[bench::alternating(args = (10usize), setup = setup_native_6e779025bfb81c51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6e779025bfb81c51)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6e779025bfb81c51)]
    fn native_6e779025bfb81c51(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6e779025bfb81c51"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e779025bfb81c51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6E779025BFB81C51,
        GROUP_NAME,
        "count_rust_12_90_d_d_6e779025bfb81c51"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6e779025bfb81c51)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e779025bfb81c51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e779025bfb81c51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e779025bfb81c51)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e779025bfb81c51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e779025bfb81c51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e779025bfb81c51)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e779025bfb81c51)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e779025bfb81c51)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e779025bfb81c51)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e779025bfb81c51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e779025bfb81c51)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e779025bfb81c51)]
    fn rust_6e779025bfb81c51(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e779025bfb81c51"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e779025bfb81c51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E779025BFB81C51,
        GROUP_NAME,
        "count_rust_12_90_d_d_6e779025bfb81c51"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e779025bfb81c51)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e779025bfb81c51)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e779025bfb81c51)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e779025bfb81c51)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e779025bfb81c51)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e779025bfb81c51)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e779025bfb81c51)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e779025bfb81c51)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e779025bfb81c51)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e779025bfb81c51)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e779025bfb81c51)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e779025bfb81c51)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e779025bfb81c51)]
    fn reference_6e779025bfb81c51(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e779025bfb81c51"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b2962f903c6b8b78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B2962F903C6B8B78,
        GROUP_NAME,
        "count_pcre_d_d_d_d_b2962f903c6b8b78"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b2962f903c6b8b78)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b2962f903c6b8b78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b2962f903c6b8b78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b2962f903c6b8b78)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b2962f903c6b8b78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b2962f903c6b8b78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b2962f903c6b8b78)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b2962f903c6b8b78)]
    #[bench::space_run(args = (8usize), setup = setup_native_b2962f903c6b8b78)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b2962f903c6b8b78)]
    #[bench::alternating(args = (10usize), setup = setup_native_b2962f903c6b8b78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b2962f903c6b8b78)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b2962f903c6b8b78)]
    fn native_b2962f903c6b8b78(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b2962f903c6b8b78"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b2962f903c6b8b78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B2962F903C6B8B78,
        GROUP_NAME,
        "count_rust_d_d_d_d_b2962f903c6b8b78"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b2962f903c6b8b78)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b2962f903c6b8b78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b2962f903c6b8b78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b2962f903c6b8b78)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b2962f903c6b8b78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b2962f903c6b8b78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b2962f903c6b8b78)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b2962f903c6b8b78)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b2962f903c6b8b78)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b2962f903c6b8b78)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b2962f903c6b8b78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b2962f903c6b8b78)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b2962f903c6b8b78)]
    fn rust_b2962f903c6b8b78(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b2962f903c6b8b78"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b2962f903c6b8b78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B2962F903C6B8B78,
        GROUP_NAME,
        "count_rust_d_d_d_d_b2962f903c6b8b78"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b2962f903c6b8b78)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b2962f903c6b8b78)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b2962f903c6b8b78)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b2962f903c6b8b78)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b2962f903c6b8b78)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b2962f903c6b8b78)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b2962f903c6b8b78)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b2962f903c6b8b78)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b2962f903c6b8b78)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b2962f903c6b8b78)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b2962f903c6b8b78)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b2962f903c6b8b78)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b2962f903c6b8b78)]
    fn reference_b2962f903c6b8b78(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b2962f903c6b8b78"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_622146838ac8b2a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_622146838AC8B2A8,
        GROUP_NAME,
        "count_rust_p_ll_p_l_622146838ac8b2a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_622146838ac8b2a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_622146838ac8b2a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_622146838ac8b2a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_622146838ac8b2a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_622146838ac8b2a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_622146838ac8b2a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_622146838ac8b2a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_622146838ac8b2a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_622146838ac8b2a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_622146838ac8b2a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_622146838ac8b2a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_622146838ac8b2a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_622146838ac8b2a8)]
    fn rust_622146838ac8b2a8(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_622146838ac8b2a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_622146838ac8b2a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_622146838AC8B2A8,
        GROUP_NAME,
        "count_rust_p_ll_p_l_622146838ac8b2a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_622146838ac8b2a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_622146838ac8b2a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_622146838ac8b2a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_622146838ac8b2a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_622146838ac8b2a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_622146838ac8b2a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_622146838ac8b2a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_622146838ac8b2a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_622146838ac8b2a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_622146838ac8b2a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_622146838ac8b2a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_622146838ac8b2a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_622146838ac8b2a8)]
    fn reference_622146838ac8b2a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_622146838ac8b2a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_161e36548f8c9569(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_161E36548F8C9569,
        GROUP_NAME,
        "count_rust_a_za_z_x80_161e36548f8c9569"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_161e36548f8c9569)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_161e36548f8c9569)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_161e36548f8c9569)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_161e36548f8c9569)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_161e36548f8c9569)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_161e36548f8c9569)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_161e36548f8c9569)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_161e36548f8c9569)]
    #[bench::space_run(args = (8usize), setup = setup_rust_161e36548f8c9569)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_161e36548f8c9569)]
    #[bench::alternating(args = (10usize), setup = setup_rust_161e36548f8c9569)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_161e36548f8c9569)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_161e36548f8c9569)]
    fn rust_161e36548f8c9569(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_161e36548f8c9569"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_161e36548f8c9569(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_161E36548F8C9569,
        GROUP_NAME,
        "count_rust_a_za_z_x80_161e36548f8c9569"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_161e36548f8c9569)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_161e36548f8c9569)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_161e36548f8c9569)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_161e36548f8c9569)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_161e36548f8c9569)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_161e36548f8c9569)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_161e36548f8c9569)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_161e36548f8c9569)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_161e36548f8c9569)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_161e36548f8c9569)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_161e36548f8c9569)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_161e36548f8c9569)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_161e36548f8c9569)]
    fn reference_161e36548f8c9569(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_161e36548f8c9569"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_25f7e27789398824(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_25F7E27789398824,
        GROUP_NAME,
        "count_rust_a_za_z_x7f_25f7e27789398824"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_25f7e27789398824)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_25f7e27789398824)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_25f7e27789398824)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_25f7e27789398824)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_25f7e27789398824)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_25f7e27789398824)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_25f7e27789398824)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_25f7e27789398824)]
    #[bench::space_run(args = (8usize), setup = setup_rust_25f7e27789398824)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_25f7e27789398824)]
    #[bench::alternating(args = (10usize), setup = setup_rust_25f7e27789398824)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_25f7e27789398824)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_25f7e27789398824)]
    fn rust_25f7e27789398824(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_25f7e27789398824"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_25f7e27789398824(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_25F7E27789398824,
        GROUP_NAME,
        "count_rust_a_za_z_x7f_25f7e27789398824"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_25f7e27789398824)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_25f7e27789398824)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_25f7e27789398824)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_25f7e27789398824)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_25f7e27789398824)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_25f7e27789398824)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_25f7e27789398824)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_25f7e27789398824)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_25f7e27789398824)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_25f7e27789398824)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_25f7e27789398824)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_25f7e27789398824)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_25f7e27789398824)]
    fn reference_25f7e27789398824(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_25f7e27789398824"
        );
        std::hint::black_box(result)
    }
    fn setup_native_70df682c78867af9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_70DF682C78867AF9,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_70df682c78867af9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_70df682c78867af9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_70df682c78867af9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_70df682c78867af9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_70df682c78867af9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_70df682c78867af9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_70df682c78867af9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_70df682c78867af9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_70df682c78867af9)]
    #[bench::space_run(args = (8usize), setup = setup_native_70df682c78867af9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_70df682c78867af9)]
    #[bench::alternating(args = (10usize), setup = setup_native_70df682c78867af9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_70df682c78867af9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_70df682c78867af9)]
    fn native_70df682c78867af9(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_70df682c78867af9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_70df682c78867af9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_70DF682C78867AF9,
        GROUP_NAME,
        "count_rust_a_za_z0_9_70df682c78867af9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_70df682c78867af9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_70df682c78867af9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_70df682c78867af9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_70df682c78867af9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_70df682c78867af9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_70df682c78867af9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_70df682c78867af9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_70df682c78867af9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_70df682c78867af9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_70df682c78867af9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_70df682c78867af9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_70df682c78867af9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_70df682c78867af9)]
    fn rust_70df682c78867af9(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_70df682c78867af9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_70df682c78867af9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_70DF682C78867AF9,
        GROUP_NAME,
        "count_rust_a_za_z0_9_70df682c78867af9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_70df682c78867af9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_70df682c78867af9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_70df682c78867af9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_70df682c78867af9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_70df682c78867af9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_70df682c78867af9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_70df682c78867af9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_70df682c78867af9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_70df682c78867af9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_70df682c78867af9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_70df682c78867af9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_70df682c78867af9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_70df682c78867af9)]
    fn reference_70df682c78867af9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_70df682c78867af9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aa5c751559fe7349(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AA5C751559FE7349,
        GROUP_NAME,
        "count_rust_style_s_aa5c751559fe7349"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aa5c751559fe7349)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aa5c751559fe7349)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aa5c751559fe7349)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aa5c751559fe7349)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aa5c751559fe7349)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aa5c751559fe7349)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aa5c751559fe7349)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aa5c751559fe7349)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aa5c751559fe7349)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aa5c751559fe7349)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aa5c751559fe7349)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aa5c751559fe7349)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aa5c751559fe7349)]
    fn rust_aa5c751559fe7349(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aa5c751559fe7349"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aa5c751559fe7349(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AA5C751559FE7349,
        GROUP_NAME,
        "count_rust_style_s_aa5c751559fe7349"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aa5c751559fe7349)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aa5c751559fe7349)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aa5c751559fe7349)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aa5c751559fe7349)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aa5c751559fe7349)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aa5c751559fe7349)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aa5c751559fe7349)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aa5c751559fe7349)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aa5c751559fe7349)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aa5c751559fe7349)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aa5c751559fe7349)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aa5c751559fe7349)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aa5c751559fe7349)]
    fn reference_aa5c751559fe7349(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aa5c751559fe7349"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc6a024767ac50c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FC6A024767AC50C1,
        GROUP_NAME,
        "count_rust_script_s_fc6a024767ac50c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fc6a024767ac50c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc6a024767ac50c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc6a024767ac50c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc6a024767ac50c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc6a024767ac50c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc6a024767ac50c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc6a024767ac50c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc6a024767ac50c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc6a024767ac50c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc6a024767ac50c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc6a024767ac50c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc6a024767ac50c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc6a024767ac50c1)]
    fn rust_fc6a024767ac50c1(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc6a024767ac50c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc6a024767ac50c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC6A024767AC50C1,
        GROUP_NAME,
        "count_rust_script_s_fc6a024767ac50c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc6a024767ac50c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc6a024767ac50c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc6a024767ac50c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc6a024767ac50c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc6a024767ac50c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc6a024767ac50c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc6a024767ac50c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc6a024767ac50c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc6a024767ac50c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc6a024767ac50c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc6a024767ac50c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc6a024767ac50c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc6a024767ac50c1)]
    fn reference_fc6a024767ac50c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc6a024767ac50c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_60dfd50b202f59ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_60DFD50B202F59EF,
        GROUP_NAME,
        "count_rust_letter_probability_smatrix_60dfd50b202f59ef"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_60dfd50b202f59ef)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_60dfd50b202f59ef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_60dfd50b202f59ef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_60dfd50b202f59ef)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_60dfd50b202f59ef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_60dfd50b202f59ef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_60dfd50b202f59ef)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_60dfd50b202f59ef)]
    #[bench::space_run(args = (8usize), setup = setup_rust_60dfd50b202f59ef)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_60dfd50b202f59ef)]
    #[bench::alternating(args = (10usize), setup = setup_rust_60dfd50b202f59ef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_60dfd50b202f59ef)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_60dfd50b202f59ef)]
    fn rust_60dfd50b202f59ef(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_60dfd50b202f59ef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_60dfd50b202f59ef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_60DFD50B202F59EF,
        GROUP_NAME,
        "count_rust_letter_probability_smatrix_60dfd50b202f59ef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_60dfd50b202f59ef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_60dfd50b202f59ef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_60dfd50b202f59ef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_60dfd50b202f59ef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_60dfd50b202f59ef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_60dfd50b202f59ef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_60dfd50b202f59ef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_60dfd50b202f59ef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_60dfd50b202f59ef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_60dfd50b202f59ef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_60dfd50b202f59ef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_60dfd50b202f59ef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_60dfd50b202f59ef)]
    fn reference_60dfd50b202f59ef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_60dfd50b202f59ef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_339395cc2ee7c1a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_339395CC2EE7C1A4,
        GROUP_NAME,
        "count_rust_i_bvalues_b_339395cc2ee7c1a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_339395cc2ee7c1a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_339395cc2ee7c1a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_339395cc2ee7c1a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_339395cc2ee7c1a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_339395cc2ee7c1a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_339395cc2ee7c1a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_339395cc2ee7c1a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_339395cc2ee7c1a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_339395cc2ee7c1a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_339395cc2ee7c1a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_339395cc2ee7c1a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_339395cc2ee7c1a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_339395cc2ee7c1a4)]
    fn rust_339395cc2ee7c1a4(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_339395cc2ee7c1a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_339395cc2ee7c1a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_339395CC2EE7C1A4,
        GROUP_NAME,
        "count_rust_i_bvalues_b_339395cc2ee7c1a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_339395cc2ee7c1a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_339395cc2ee7c1a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_339395cc2ee7c1a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_339395cc2ee7c1a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_339395cc2ee7c1a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_339395cc2ee7c1a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_339395cc2ee7c1a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_339395cc2ee7c1a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_339395cc2ee7c1a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_339395cc2ee7c1a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_339395cc2ee7c1a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_339395cc2ee7c1a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_339395cc2ee7c1a4)]
    fn reference_339395cc2ee7c1a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_339395cc2ee7c1a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a6f676c383c4cb4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A6F676C383C4CB4,
        GROUP_NAME,
        "count_rust_beval_s_1a6f676c383c4cb4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a6f676c383c4cb4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a6f676c383c4cb4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a6f676c383c4cb4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a6f676c383c4cb4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a6f676c383c4cb4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a6f676c383c4cb4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a6f676c383c4cb4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a6f676c383c4cb4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a6f676c383c4cb4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a6f676c383c4cb4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a6f676c383c4cb4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a6f676c383c4cb4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a6f676c383c4cb4)]
    fn rust_1a6f676c383c4cb4(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a6f676c383c4cb4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a6f676c383c4cb4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A6F676C383C4CB4,
        GROUP_NAME,
        "count_rust_beval_s_1a6f676c383c4cb4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a6f676c383c4cb4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a6f676c383c4cb4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a6f676c383c4cb4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a6f676c383c4cb4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a6f676c383c4cb4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a6f676c383c4cb4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a6f676c383c4cb4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a6f676c383c4cb4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a6f676c383c4cb4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a6f676c383c4cb4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a6f676c383c4cb4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a6f676c383c4cb4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a6f676c383c4cb4)]
    fn reference_1a6f676c383c4cb4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a6f676c383c4cb4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_57bf18c096fac1f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_57BF18C096FAC1F8,
        GROUP_NAME,
        "count_rust_bexecute_s_w_57bf18c096fac1f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_57bf18c096fac1f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_57bf18c096fac1f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_57bf18c096fac1f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_57bf18c096fac1f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_57bf18c096fac1f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_57bf18c096fac1f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_57bf18c096fac1f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_57bf18c096fac1f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_57bf18c096fac1f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_57bf18c096fac1f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_57bf18c096fac1f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_57bf18c096fac1f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_57bf18c096fac1f8)]
    fn rust_57bf18c096fac1f8(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_57bf18c096fac1f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57bf18c096fac1f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57BF18C096FAC1F8,
        GROUP_NAME,
        "count_rust_bexecute_s_w_57bf18c096fac1f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57bf18c096fac1f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57bf18c096fac1f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57bf18c096fac1f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57bf18c096fac1f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57bf18c096fac1f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57bf18c096fac1f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57bf18c096fac1f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57bf18c096fac1f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57bf18c096fac1f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57bf18c096fac1f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57bf18c096fac1f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57bf18c096fac1f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57bf18c096fac1f8)]
    fn reference_57bf18c096fac1f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57bf18c096fac1f8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_11c59fb589ad6cf4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_11C59FB589AD6CF4,
        GROUP_NAME,
        "count_pcre_inc_php_11c59fb589ad6cf4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_11c59fb589ad6cf4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_11c59fb589ad6cf4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_11c59fb589ad6cf4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_11c59fb589ad6cf4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_11c59fb589ad6cf4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_11c59fb589ad6cf4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_11c59fb589ad6cf4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_11c59fb589ad6cf4)]
    #[bench::space_run(args = (8usize), setup = setup_native_11c59fb589ad6cf4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_11c59fb589ad6cf4)]
    #[bench::alternating(args = (10usize), setup = setup_native_11c59fb589ad6cf4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_11c59fb589ad6cf4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_11c59fb589ad6cf4)]
    fn native_11c59fb589ad6cf4(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_11c59fb589ad6cf4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_11c59fb589ad6cf4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_11C59FB589AD6CF4,
        GROUP_NAME,
        "count_rust_inc_php_11c59fb589ad6cf4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_11c59fb589ad6cf4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_11c59fb589ad6cf4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_11c59fb589ad6cf4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_11c59fb589ad6cf4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_11c59fb589ad6cf4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_11c59fb589ad6cf4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_11c59fb589ad6cf4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_11c59fb589ad6cf4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_11c59fb589ad6cf4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_11c59fb589ad6cf4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_11c59fb589ad6cf4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_11c59fb589ad6cf4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_11c59fb589ad6cf4)]
    fn rust_11c59fb589ad6cf4(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_11c59fb589ad6cf4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11c59fb589ad6cf4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11C59FB589AD6CF4,
        GROUP_NAME,
        "count_rust_inc_php_11c59fb589ad6cf4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11c59fb589ad6cf4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11c59fb589ad6cf4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11c59fb589ad6cf4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11c59fb589ad6cf4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11c59fb589ad6cf4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11c59fb589ad6cf4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11c59fb589ad6cf4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11c59fb589ad6cf4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11c59fb589ad6cf4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11c59fb589ad6cf4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11c59fb589ad6cf4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11c59fb589ad6cf4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11c59fb589ad6cf4)]
    fn reference_11c59fb589ad6cf4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11c59fb589ad6cf4"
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
                criterion::BenchmarkId::new(NATIVE_6089E5FA8B745A7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6089e5fa8b745a7d(regime);
                    bencher.iter(|| native_6089e5fa8b745a7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6089E5FA8B745A7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6089e5fa8b745a7d(regime);
                    bencher.iter(|| rust_6089e5fa8b745a7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6089E5FA8B745A7D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6089e5fa8b745a7d(regime);
                    bencher.iter(|| reference_6089e5fa8b745a7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_79BBA7C39493DFE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_79bba7c39493dfe4(regime);
                    bencher.iter(|| native_79bba7c39493dfe4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79BBA7C39493DFE4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79bba7c39493dfe4(regime);
                    bencher.iter(|| rust_79bba7c39493dfe4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79BBA7C39493DFE4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79bba7c39493dfe4(regime);
                    bencher.iter(|| reference_79bba7c39493dfe4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6E779025BFB81C51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6e779025bfb81c51(regime);
                    bencher.iter(|| native_6e779025bfb81c51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E779025BFB81C51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e779025bfb81c51(regime);
                    bencher.iter(|| rust_6e779025bfb81c51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E779025BFB81C51.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e779025bfb81c51(regime);
                    bencher.iter(|| reference_6e779025bfb81c51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B2962F903C6B8B78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b2962f903c6b8b78(regime);
                    bencher.iter(|| native_b2962f903c6b8b78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B2962F903C6B8B78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b2962f903c6b8b78(regime);
                    bencher.iter(|| rust_b2962f903c6b8b78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B2962F903C6B8B78.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b2962f903c6b8b78(regime);
                    bencher.iter(|| reference_b2962f903c6b8b78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_622146838AC8B2A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_622146838ac8b2a8(regime);
                    bencher.iter(|| rust_622146838ac8b2a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_622146838AC8B2A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_622146838ac8b2a8(regime);
                    bencher.iter(|| reference_622146838ac8b2a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_161E36548F8C9569.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_161e36548f8c9569(regime);
                    bencher.iter(|| rust_161e36548f8c9569(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_161E36548F8C9569.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_161e36548f8c9569(regime);
                    bencher.iter(|| reference_161e36548f8c9569(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_25F7E27789398824.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_25f7e27789398824(regime);
                    bencher.iter(|| rust_25f7e27789398824(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_25F7E27789398824.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_25f7e27789398824(regime);
                    bencher.iter(|| reference_25f7e27789398824(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_70DF682C78867AF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_70df682c78867af9(regime);
                    bencher.iter(|| native_70df682c78867af9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_70DF682C78867AF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_70df682c78867af9(regime);
                    bencher.iter(|| rust_70df682c78867af9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_70DF682C78867AF9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_70df682c78867af9(regime);
                    bencher.iter(|| reference_70df682c78867af9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AA5C751559FE7349.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aa5c751559fe7349(regime);
                    bencher.iter(|| rust_aa5c751559fe7349(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AA5C751559FE7349.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aa5c751559fe7349(regime);
                    bencher.iter(|| reference_aa5c751559fe7349(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC6A024767AC50C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc6a024767ac50c1(regime);
                    bencher.iter(|| rust_fc6a024767ac50c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC6A024767AC50C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc6a024767ac50c1(regime);
                    bencher.iter(|| reference_fc6a024767ac50c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_60DFD50B202F59EF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_60dfd50b202f59ef(regime);
                    bencher.iter(|| rust_60dfd50b202f59ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_60DFD50B202F59EF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_60dfd50b202f59ef(regime);
                    bencher.iter(|| reference_60dfd50b202f59ef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_339395CC2EE7C1A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_339395cc2ee7c1a4(regime);
                    bencher.iter(|| rust_339395cc2ee7c1a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_339395CC2EE7C1A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_339395cc2ee7c1a4(regime);
                    bencher.iter(|| reference_339395cc2ee7c1a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A6F676C383C4CB4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a6f676c383c4cb4(regime);
                    bencher.iter(|| rust_1a6f676c383c4cb4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A6F676C383C4CB4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a6f676c383c4cb4(regime);
                    bencher.iter(|| reference_1a6f676c383c4cb4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_57BF18C096FAC1F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_57bf18c096fac1f8(regime);
                    bencher.iter(|| rust_57bf18c096fac1f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57BF18C096FAC1F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57bf18c096fac1f8(regime);
                    bencher.iter(|| reference_57bf18c096fac1f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_11C59FB589AD6CF4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_11c59fb589ad6cf4(regime);
                    bencher.iter(|| native_11c59fb589ad6cf4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_11C59FB589AD6CF4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_11c59fb589ad6cf4(regime);
                    bencher.iter(|| rust_11c59fb589ad6cf4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11C59FB589AD6CF4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11c59fb589ad6cf4(regime);
                    bencher.iter(|| reference_11c59fb589ad6cf4(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_6089E5FA8B745A7D , RUST_6089E5FA8B745A7D , REFERENCE_6089E5FA8B745A7D , NATIVE_79BBA7C39493DFE4 , RUST_79BBA7C39493DFE4 , REFERENCE_79BBA7C39493DFE4 , NATIVE_6E779025BFB81C51 , RUST_6E779025BFB81C51 , REFERENCE_6E779025BFB81C51 , NATIVE_B2962F903C6B8B78 , RUST_B2962F903C6B8B78 , REFERENCE_B2962F903C6B8B78 , RUST_622146838AC8B2A8 , REFERENCE_622146838AC8B2A8 , RUST_161E36548F8C9569 , REFERENCE_161E36548F8C9569 , RUST_25F7E27789398824 , REFERENCE_25F7E27789398824 , NATIVE_70DF682C78867AF9 , RUST_70DF682C78867AF9 , REFERENCE_70DF682C78867AF9 , RUST_AA5C751559FE7349 , REFERENCE_AA5C751559FE7349 , RUST_FC6A024767AC50C1 , REFERENCE_FC6A024767AC50C1 , RUST_60DFD50B202F59EF , REFERENCE_60DFD50B202F59EF , RUST_339395CC2EE7C1A4 , REFERENCE_339395CC2EE7C1A4 , RUST_1A6F676C383C4CB4 , REFERENCE_1A6F676C383C4CB4 , RUST_57BF18C096FAC1F8 , REFERENCE_57BF18C096FAC1F8 , NATIVE_11C59FB589AD6CF4 , RUST_11C59FB589AD6CF4 , REFERENCE_11C59FB589AD6CF4] , } , } ,);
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
