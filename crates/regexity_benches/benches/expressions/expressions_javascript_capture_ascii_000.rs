//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_capture_ascii_000";
regexity::regex!(
    Native0,
    "(\\(module has no exports\\))",
    dialect = JavaScript
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(\\(module has no exports\\))", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(Emitted value instead of an instance of Error)",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(Emitted value instead of an instance of Error)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(Set 'mode' option to 'development' or 'production')",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(Set 'mode' option to 'development' or 'production')",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(\\t \\* Whether the property is deprecated or not\\. If deprecated\\n\\t \\* the property contains the deprecation message\\.\\n\\t \\*\\/\\n\\tdeprecated\\?: string;)\\n}",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(\\t \\* Whether the property is deprecated or not\\. If deprecated\\n\\t \\* the property contains the deprecation message\\.\\n\\t \\*\\/\\n\\tdeprecated\\?: string;)\\n}",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "<\\/(script)", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "<\\/(script)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "<\\/(style)", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "<\\/(style)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
static ENTRIES: [support::Entry; 6usize] = [
    support::Entry {
        local: 0usize,
        index: 2599usize,
        id: "4631a262e6c2c329",
        pattern: "(\\(module has no exports\\))",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/stats/DefaultStatsPrinterPlugin.js",
        dialect: "javascript",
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
        index: 1930usize,
        id: "52da3813fe88e37b",
        pattern: "(Emitted value instead of an instance of Error)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/stats/DefaultStatsPrinterPlugin.js",
        dialect: "javascript",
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
        index: 2161usize,
        id: "bc571319349f686c",
        pattern: "(Set 'mode' option to 'development' or 'production')",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/stats/DefaultStatsPrinterPlugin.js",
        dialect: "javascript",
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
        index: 2845usize,
        id: "26df60a2abaf9af9",
        pattern: "(\\t \\* Whether the property is deprecated or not\\. If deprecated\\n\\t \\* the property contains the deprecation message\\.\\n\\t \\*\\/\\n\\tdeprecated\\?: string;)\\n}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/microsoft/TypeScript/blob/5739027c9a7df24e27123f453a50c011b37717b6/tsc/internal/lsp/lsproto/_generate/fetchModel.mts",
        dialect: "javascript",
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
        index: 4319usize,
        id: "9302bfc5c8df5260",
        pattern: "<\\/(script)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/HtmlGenerator.js",
        dialect: "javascript",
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
        index: 4320usize,
        id: "e59ae666abc0828a",
        pattern: "<\\/(style)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/HtmlGenerator.js",
        dialect: "javascript",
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
];
mod measurements {
    use super::*;
    fn setup_rust_4631a262e6c2c329(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4631A262E6C2C329,
        GROUP_NAME,
        "count_rust_module_has_no_exports_4631a262e6c2c329"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4631a262e6c2c329)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4631a262e6c2c329)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4631a262e6c2c329)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4631a262e6c2c329)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4631a262e6c2c329)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4631a262e6c2c329)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4631a262e6c2c329)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4631a262e6c2c329)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4631a262e6c2c329)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4631a262e6c2c329)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4631a262e6c2c329)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4631a262e6c2c329)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4631a262e6c2c329)]
    fn rust_4631a262e6c2c329(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4631a262e6c2c329"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4631a262e6c2c329(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4631A262E6C2C329,
        GROUP_NAME,
        "count_rust_module_has_no_exports_4631a262e6c2c329"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4631a262e6c2c329)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4631a262e6c2c329)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4631a262e6c2c329)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4631a262e6c2c329)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4631a262e6c2c329)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4631a262e6c2c329)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4631a262e6c2c329)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4631a262e6c2c329)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4631a262e6c2c329)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4631a262e6c2c329)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4631a262e6c2c329)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4631a262e6c2c329)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4631a262e6c2c329)]
    fn reference_4631a262e6c2c329(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4631a262e6c2c329"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52da3813fe88e37b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_52DA3813FE88E37B,
        GROUP_NAME,
        "count_rust_emitted_value_instead_of_52da3813fe88e37b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_52da3813fe88e37b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52da3813fe88e37b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52da3813fe88e37b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52da3813fe88e37b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52da3813fe88e37b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52da3813fe88e37b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52da3813fe88e37b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52da3813fe88e37b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52da3813fe88e37b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52da3813fe88e37b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52da3813fe88e37b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52da3813fe88e37b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52da3813fe88e37b)]
    fn rust_52da3813fe88e37b(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52da3813fe88e37b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52da3813fe88e37b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52DA3813FE88E37B,
        GROUP_NAME,
        "count_rust_emitted_value_instead_of_52da3813fe88e37b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52da3813fe88e37b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52da3813fe88e37b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52da3813fe88e37b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52da3813fe88e37b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52da3813fe88e37b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52da3813fe88e37b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52da3813fe88e37b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52da3813fe88e37b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52da3813fe88e37b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52da3813fe88e37b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52da3813fe88e37b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52da3813fe88e37b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52da3813fe88e37b)]
    fn reference_52da3813fe88e37b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52da3813fe88e37b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc571319349f686c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BC571319349F686C,
        GROUP_NAME,
        "count_rust_set_mode_option_to_bc571319349f686c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bc571319349f686c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc571319349f686c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc571319349f686c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc571319349f686c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc571319349f686c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc571319349f686c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc571319349f686c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc571319349f686c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc571319349f686c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc571319349f686c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc571319349f686c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc571319349f686c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc571319349f686c)]
    fn rust_bc571319349f686c(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc571319349f686c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc571319349f686c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC571319349F686C,
        GROUP_NAME,
        "count_rust_set_mode_option_to_bc571319349f686c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc571319349f686c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc571319349f686c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc571319349f686c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc571319349f686c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc571319349f686c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc571319349f686c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc571319349f686c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc571319349f686c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc571319349f686c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc571319349f686c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc571319349f686c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc571319349f686c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc571319349f686c)]
    fn reference_bc571319349f686c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc571319349f686c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26df60a2abaf9af9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_26DF60A2ABAF9AF9,
        GROUP_NAME,
        "count_rust_t_whether_the_property_26df60a2abaf9af9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_26df60a2abaf9af9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26df60a2abaf9af9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26df60a2abaf9af9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26df60a2abaf9af9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26df60a2abaf9af9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26df60a2abaf9af9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26df60a2abaf9af9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26df60a2abaf9af9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26df60a2abaf9af9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26df60a2abaf9af9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26df60a2abaf9af9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26df60a2abaf9af9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26df60a2abaf9af9)]
    fn rust_26df60a2abaf9af9(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26df60a2abaf9af9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26df60a2abaf9af9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26DF60A2ABAF9AF9,
        GROUP_NAME,
        "count_rust_t_whether_the_property_26df60a2abaf9af9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26df60a2abaf9af9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26df60a2abaf9af9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26df60a2abaf9af9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26df60a2abaf9af9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26df60a2abaf9af9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26df60a2abaf9af9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26df60a2abaf9af9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26df60a2abaf9af9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26df60a2abaf9af9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26df60a2abaf9af9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26df60a2abaf9af9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26df60a2abaf9af9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26df60a2abaf9af9)]
    fn reference_26df60a2abaf9af9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26df60a2abaf9af9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9302bfc5c8df5260(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9302BFC5C8DF5260,
        GROUP_NAME,
        "count_rust_script_9302bfc5c8df5260"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9302bfc5c8df5260)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9302bfc5c8df5260)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9302bfc5c8df5260)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9302bfc5c8df5260)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9302bfc5c8df5260)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9302bfc5c8df5260)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9302bfc5c8df5260)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9302bfc5c8df5260)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9302bfc5c8df5260)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9302bfc5c8df5260)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9302bfc5c8df5260)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9302bfc5c8df5260)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9302bfc5c8df5260)]
    fn rust_9302bfc5c8df5260(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9302bfc5c8df5260"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9302bfc5c8df5260(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9302BFC5C8DF5260,
        GROUP_NAME,
        "count_rust_script_9302bfc5c8df5260"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9302bfc5c8df5260)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9302bfc5c8df5260)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9302bfc5c8df5260)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9302bfc5c8df5260)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9302bfc5c8df5260)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9302bfc5c8df5260)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9302bfc5c8df5260)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9302bfc5c8df5260)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9302bfc5c8df5260)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9302bfc5c8df5260)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9302bfc5c8df5260)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9302bfc5c8df5260)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9302bfc5c8df5260)]
    fn reference_9302bfc5c8df5260(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9302bfc5c8df5260"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e59ae666abc0828a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E59AE666ABC0828A, GROUP_NAME, "count_rust_style_e59ae666abc0828a")]
    #[bench::empty(args = (0usize), setup = setup_rust_e59ae666abc0828a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e59ae666abc0828a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e59ae666abc0828a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e59ae666abc0828a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e59ae666abc0828a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e59ae666abc0828a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e59ae666abc0828a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e59ae666abc0828a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e59ae666abc0828a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e59ae666abc0828a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e59ae666abc0828a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e59ae666abc0828a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e59ae666abc0828a)]
    fn rust_e59ae666abc0828a(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e59ae666abc0828a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e59ae666abc0828a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E59AE666ABC0828A,
        GROUP_NAME,
        "count_rust_style_e59ae666abc0828a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e59ae666abc0828a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e59ae666abc0828a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e59ae666abc0828a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e59ae666abc0828a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e59ae666abc0828a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e59ae666abc0828a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e59ae666abc0828a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e59ae666abc0828a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e59ae666abc0828a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e59ae666abc0828a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e59ae666abc0828a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e59ae666abc0828a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e59ae666abc0828a)]
    fn reference_e59ae666abc0828a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e59ae666abc0828a"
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
                criterion::BenchmarkId::new(RUST_4631A262E6C2C329.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4631a262e6c2c329(regime);
                    bencher.iter(|| rust_4631a262e6c2c329(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4631A262E6C2C329.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4631a262e6c2c329(regime);
                    bencher.iter(|| reference_4631a262e6c2c329(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52DA3813FE88E37B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52da3813fe88e37b(regime);
                    bencher.iter(|| rust_52da3813fe88e37b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52DA3813FE88E37B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52da3813fe88e37b(regime);
                    bencher.iter(|| reference_52da3813fe88e37b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC571319349F686C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc571319349f686c(regime);
                    bencher.iter(|| rust_bc571319349f686c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC571319349F686C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc571319349f686c(regime);
                    bencher.iter(|| reference_bc571319349f686c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26DF60A2ABAF9AF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26df60a2abaf9af9(regime);
                    bencher.iter(|| rust_26df60a2abaf9af9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26DF60A2ABAF9AF9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26df60a2abaf9af9(regime);
                    bencher.iter(|| reference_26df60a2abaf9af9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9302BFC5C8DF5260.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9302bfc5c8df5260(regime);
                    bencher.iter(|| rust_9302bfc5c8df5260(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9302BFC5C8DF5260.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9302bfc5c8df5260(regime);
                    bencher.iter(|| reference_9302bfc5c8df5260(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E59AE666ABC0828A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e59ae666abc0828a(regime);
                    bencher.iter(|| rust_e59ae666abc0828a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E59AE666ABC0828A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e59ae666abc0828a(regime);
                    bencher.iter(|| reference_e59ae666abc0828a(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_4631A262E6C2C329 , REFERENCE_4631A262E6C2C329 , RUST_52DA3813FE88E37B , REFERENCE_52DA3813FE88E37B , RUST_BC571319349F686C , REFERENCE_BC571319349F686C , RUST_26DF60A2ABAF9AF9 , REFERENCE_26DF60A2ABAF9AF9 , RUST_9302BFC5C8DF5260 , REFERENCE_9302BFC5C8DF5260 , RUST_E59AE666ABC0828A , REFERENCE_E59AE666ABC0828A] , } , } ,);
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
