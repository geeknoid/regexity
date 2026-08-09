//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_lookbehind_003";
regexity::regex!(
    Native0,
    "\\b(?<!\\.)([iu]\\d+|[iu]size|comptime_int)\\b",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "\\b(?<!\\w['’`()])\\p{Lower}", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "\\b(\\d(?(?<=0)[\\d\\.,]+|[\\d\\.,]*))x(\\d[\\d\\.,]*)\\b",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "\\b(https?://(?!rt\\.example\\.com)[.a-z0-9/_:-]+(?<!\\.))",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "^((?<!\\.)_[0-9A-F][0-9A-F\\.]*)+$",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "^(?:(?<![\\.e])_[0-9][0-9e\\.]*)+$",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "^(?<!\\.)[a-z0-9\\.]+(?!\\.)$", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "^(data:[a-z,;])|(([a-z]+:)?(?<!data:)//)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "^\\s*([a-zA-Z][a-zA-Z0-9_]*)\\s+([a-zA-Z][a-zA-Z0-9_]*)(?<!begin|if)\\s*(?=\\(|$)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
static ENTRIES: [support::Entry; 9usize] = [
    support::Entry {
        local: 0usize,
        index: 7617usize,
        id: "1373f4324a4711e1",
        pattern: "\\b(?<!\\.)([iu]\\d+|[iu]size|comptime_int)\\b",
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
            "regex parse error:\n    \\b(?<!\\.)([iu]\\d+|[iu]size|comptime_int)\\b\n      ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 7618usize,
        id: "d70919d07e24578d",
        pattern: "\\b(?<!\\w['’`()])\\p{Lower}",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activesupport/lib/active_support/inflector/methods.rb",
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
            "regex parse error:\n    \\b(?<!\\w['’`()])\\p{Lower}\n      ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 7659usize,
        id: "732c3d2526553bb3",
        pattern: "\\b(\\d(?(?<=0)[\\d\\.,]+|[\\d\\.,]*))x(\\d[\\d\\.,]*)\\b",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
            "regex parse error:\n    \\b(\\d(?(?<=0)[\\d\\.,]+|[\\d\\.,]*))x(\\d[\\d\\.,]*)\\b\n           ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 7702usize,
        id: "5008d195db7ca587",
        pattern: "\\b(https?://(?!rt\\.example\\.com)[.a-z0-9/_:-]+(?<!\\.))",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/devel/tools/rt-static-docs",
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
            "regex parse error:\n    \\b(https?://(?!rt\\.example\\.com)[.a-z0-9/_:-]+(?<!\\.))\n                ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 8782usize,
        id: "13d8818dcfc0b0df",
        pattern: "^((?<!\\.)_[0-9A-F][0-9A-F\\.]*)+$",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Tokenizers/PHP.php",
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
            "regex parse error:\n    ^((?<!\\.)_[0-9A-F][0-9A-F\\.]*)+$\n      ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 9026usize,
        id: "1831793f11441074",
        pattern: "^(?:(?<![\\.e])_[0-9][0-9e\\.]*)+$",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Tokenizers/PHP.php",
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
            "regex parse error:\n    ^(?:(?<![\\.e])_[0-9][0-9e\\.]*)+$\n        ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 9328usize,
        id: "5088c35c09abd8b4",
        pattern: "^(?<!\\.)[a-z0-9\\.]+(?!\\.)$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Mail.php",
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
            "regex parse error:\n    ^(?<!\\.)[a-z0-9\\.]+(?!\\.)$\n     ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 10127usize,
        id: "c35e72185e3fde08",
        pattern: "^(data:[a-z,;])|(([a-z]+:)?(?<!data:)//)",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/helpers/html_helper.php",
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
            "regex parse error:\n    ^(data:[a-z,;])|(([a-z]+:)?(?<!data:)//)\n                               ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 12089usize,
        id: "26d623605b5da05d",
        pattern: "^\\s*([a-zA-Z][a-zA-Z0-9_]*)\\s+([a-zA-Z][a-zA-Z0-9_]*)(?<!begin|if)\\s*(?=\\(|$)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/Digital-EDA/Digital-IDE/blob/a2ac69c5c589929ca92d5b50a6f3c44535a394bb/syntaxes/vvp.tmLanguage.json",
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
            "regex parse error:\n    ^\\s*([a-zA-Z][a-zA-Z0-9_]*)\\s+([a-zA-Z][a-zA-Z0-9_]*)(?<!begin|if)\\s*(?=\\(|$)\n                                                         ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_1373f4324a4711e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1373F4324A4711E1,
        GROUP_NAME,
        "count_pcre_b_iu_d_iu_1373f4324a4711e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1373f4324a4711e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1373f4324a4711e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1373f4324a4711e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1373f4324a4711e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1373f4324a4711e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1373f4324a4711e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1373f4324a4711e1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1373f4324a4711e1)]
    #[bench::space_run(args = (8usize), setup = setup_native_1373f4324a4711e1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1373f4324a4711e1)]
    #[bench::alternating(args = (10usize), setup = setup_native_1373f4324a4711e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1373f4324a4711e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1373f4324a4711e1)]
    fn native_1373f4324a4711e1(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1373f4324a4711e1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d70919d07e24578d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D70919D07E24578D,
        GROUP_NAME,
        "count_pcre_b_w_p_lower_d70919d07e24578d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d70919d07e24578d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d70919d07e24578d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d70919d07e24578d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d70919d07e24578d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d70919d07e24578d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d70919d07e24578d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d70919d07e24578d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d70919d07e24578d)]
    #[bench::space_run(args = (8usize), setup = setup_native_d70919d07e24578d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d70919d07e24578d)]
    #[bench::alternating(args = (10usize), setup = setup_native_d70919d07e24578d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d70919d07e24578d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d70919d07e24578d)]
    fn native_d70919d07e24578d(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d70919d07e24578d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_732c3d2526553bb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_732C3D2526553BB3,
        GROUP_NAME,
        "count_pcre_b_d_0_d_732c3d2526553bb3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_732c3d2526553bb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_732c3d2526553bb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_732c3d2526553bb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_732c3d2526553bb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_732c3d2526553bb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_732c3d2526553bb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_732c3d2526553bb3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_732c3d2526553bb3)]
    #[bench::space_run(args = (8usize), setup = setup_native_732c3d2526553bb3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_732c3d2526553bb3)]
    #[bench::alternating(args = (10usize), setup = setup_native_732c3d2526553bb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_732c3d2526553bb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_732c3d2526553bb3)]
    fn native_732c3d2526553bb3(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_732c3d2526553bb3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5008d195db7ca587(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5008D195DB7CA587,
        GROUP_NAME,
        "count_pcre_b_https_rt_example_5008d195db7ca587"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5008d195db7ca587)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5008d195db7ca587)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5008d195db7ca587)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5008d195db7ca587)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5008d195db7ca587)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5008d195db7ca587)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5008d195db7ca587)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5008d195db7ca587)]
    #[bench::space_run(args = (8usize), setup = setup_native_5008d195db7ca587)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5008d195db7ca587)]
    #[bench::alternating(args = (10usize), setup = setup_native_5008d195db7ca587)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5008d195db7ca587)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5008d195db7ca587)]
    fn native_5008d195db7ca587(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5008d195db7ca587"
        );
        std::hint::black_box(result)
    }
    fn setup_native_13d8818dcfc0b0df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_13D8818DCFC0B0DF,
        GROUP_NAME,
        "count_pcre_0_9a_f_0_13d8818dcfc0b0df"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_13d8818dcfc0b0df)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_13d8818dcfc0b0df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_13d8818dcfc0b0df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_13d8818dcfc0b0df)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_13d8818dcfc0b0df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_13d8818dcfc0b0df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_13d8818dcfc0b0df)]
    #[bench::zero_run(args = (7usize), setup = setup_native_13d8818dcfc0b0df)]
    #[bench::space_run(args = (8usize), setup = setup_native_13d8818dcfc0b0df)]
    #[bench::newline_run(args = (9usize), setup = setup_native_13d8818dcfc0b0df)]
    #[bench::alternating(args = (10usize), setup = setup_native_13d8818dcfc0b0df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_13d8818dcfc0b0df)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_13d8818dcfc0b0df)]
    fn native_13d8818dcfc0b0df(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_13d8818dcfc0b0df"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1831793f11441074(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1831793F11441074,
        GROUP_NAME,
        "count_pcre_e_0_9_0_1831793f11441074"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1831793f11441074)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1831793f11441074)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1831793f11441074)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1831793f11441074)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1831793f11441074)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1831793f11441074)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1831793f11441074)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1831793f11441074)]
    #[bench::space_run(args = (8usize), setup = setup_native_1831793f11441074)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1831793f11441074)]
    #[bench::alternating(args = (10usize), setup = setup_native_1831793f11441074)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1831793f11441074)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1831793f11441074)]
    fn native_1831793f11441074(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1831793f11441074"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5088c35c09abd8b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5088C35C09ABD8B4,
        GROUP_NAME,
        "count_pcre_a_z0_9_5088c35c09abd8b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5088c35c09abd8b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5088c35c09abd8b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5088c35c09abd8b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5088c35c09abd8b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5088c35c09abd8b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5088c35c09abd8b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5088c35c09abd8b4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5088c35c09abd8b4)]
    #[bench::space_run(args = (8usize), setup = setup_native_5088c35c09abd8b4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5088c35c09abd8b4)]
    #[bench::alternating(args = (10usize), setup = setup_native_5088c35c09abd8b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5088c35c09abd8b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5088c35c09abd8b4)]
    fn native_5088c35c09abd8b4(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5088c35c09abd8b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c35e72185e3fde08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C35E72185E3FDE08,
        GROUP_NAME,
        "count_pcre_data_a_z_a_c35e72185e3fde08"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c35e72185e3fde08)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c35e72185e3fde08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c35e72185e3fde08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c35e72185e3fde08)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c35e72185e3fde08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c35e72185e3fde08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c35e72185e3fde08)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c35e72185e3fde08)]
    #[bench::space_run(args = (8usize), setup = setup_native_c35e72185e3fde08)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c35e72185e3fde08)]
    #[bench::alternating(args = (10usize), setup = setup_native_c35e72185e3fde08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c35e72185e3fde08)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c35e72185e3fde08)]
    fn native_c35e72185e3fde08(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c35e72185e3fde08"
        );
        std::hint::black_box(result)
    }
    fn setup_native_26d623605b5da05d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_26D623605B5DA05D,
        GROUP_NAME,
        "count_pcre_s_a_za_z_26d623605b5da05d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_26d623605b5da05d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_26d623605b5da05d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_26d623605b5da05d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_26d623605b5da05d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_26d623605b5da05d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_26d623605b5da05d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_26d623605b5da05d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_26d623605b5da05d)]
    #[bench::space_run(args = (8usize), setup = setup_native_26d623605b5da05d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_26d623605b5da05d)]
    #[bench::alternating(args = (10usize), setup = setup_native_26d623605b5da05d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_26d623605b5da05d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_26d623605b5da05d)]
    fn native_26d623605b5da05d(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_26d623605b5da05d"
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
                criterion::BenchmarkId::new(NATIVE_1373F4324A4711E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1373f4324a4711e1(regime);
                    bencher.iter(|| native_1373f4324a4711e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D70919D07E24578D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d70919d07e24578d(regime);
                    bencher.iter(|| native_d70919d07e24578d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_732C3D2526553BB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_732c3d2526553bb3(regime);
                    bencher.iter(|| native_732c3d2526553bb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5008D195DB7CA587.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5008d195db7ca587(regime);
                    bencher.iter(|| native_5008d195db7ca587(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_13D8818DCFC0B0DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_13d8818dcfc0b0df(regime);
                    bencher.iter(|| native_13d8818dcfc0b0df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1831793F11441074.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1831793f11441074(regime);
                    bencher.iter(|| native_1831793f11441074(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5088C35C09ABD8B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5088c35c09abd8b4(regime);
                    bencher.iter(|| native_5088c35c09abd8b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C35E72185E3FDE08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c35e72185e3fde08(regime);
                    bencher.iter(|| native_c35e72185e3fde08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_26D623605B5DA05D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_26d623605b5da05d(regime);
                    bencher.iter(|| native_26d623605b5da05d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_1373F4324A4711E1 , NATIVE_D70919D07E24578D , NATIVE_732C3D2526553BB3 , NATIVE_5008D195DB7CA587 , NATIVE_13D8818DCFC0B0DF , NATIVE_1831793F11441074 , NATIVE_5088C35C09ABD8B4 , NATIVE_C35E72185E3FDE08 , NATIVE_26D623605B5DA05D] , } , } ,);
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
