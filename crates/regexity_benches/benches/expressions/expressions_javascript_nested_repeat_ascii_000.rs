//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_nested_repeat_ascii_000";
regexity::regex!(Native0, "((?:WC+[\\/:])*)", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "((?:WC+[\\/:])*)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "\\.(Symbol\\.(?:[a-z]+[A-Z]?)+)",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\.(Symbol\\.(?:[a-z]+[A-Z]?)+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "__WEBPACK_HTML_INLINE__([0-9a-f]+)__([a-z]+)(?:__[0-9a-f]+)?__END__",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "__WEBPACK_HTML_INLINE__([0-9a-f]+)__([a-z]+)(?:__[0-9a-f]+)?__END__",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "__WEBPACK_HTML_INLINE__[0-9a-f]+__[a-z]+(?:__[0-9a-f]+)?__END__",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "__WEBPACK_HTML_INLINE__[0-9a-f]+__[a-z]+(?:__[0-9a-f]+)?__END__",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(WCOD+)?", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(WCOD+)?", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
static ENTRIES: [support::Entry; 5usize] = [
    support::Entry {
        local: 0usize,
        index: 554usize,
        id: "3152350280e4c5d6",
        pattern: "((?:WC+[\\/:])*)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/animation/PropertyBinding.js",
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
        index: 6624usize,
        id: "a8728f994708b01f",
        pattern: "\\.(Symbol\\.(?:[a-z]+[A-Z]?)+)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lib/main/build-doc.js",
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
        index: 13010usize,
        id: "f6e47ddab4794b95",
        pattern: "__WEBPACK_HTML_INLINE__([0-9a-f]+)__([a-z]+)(?:__[0-9a-f]+)?__END__",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/HtmlGenerator.js",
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
        index: 13011usize,
        id: "9f7dbed766888305",
        pattern: "__WEBPACK_HTML_INLINE__[0-9a-f]+__[a-z]+(?:__[0-9a-f]+)?__END__",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/HtmlModulesPlugin.js",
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
        index: 2233usize,
        id: "a206c5b50bc8288b",
        pattern: "(WCOD+)?",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/animation/PropertyBinding.js",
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
];
mod measurements {
    use super::*;
    fn setup_rust_3152350280e4c5d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3152350280E4C5D6, GROUP_NAME, "count_rust_wc_3152350280e4c5d6")]
    #[bench::empty(args = (0usize), setup = setup_rust_3152350280e4c5d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3152350280e4c5d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3152350280e4c5d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3152350280e4c5d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3152350280e4c5d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3152350280e4c5d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3152350280e4c5d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3152350280e4c5d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3152350280e4c5d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3152350280e4c5d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3152350280e4c5d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3152350280e4c5d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3152350280e4c5d6)]
    fn rust_3152350280e4c5d6(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3152350280e4c5d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3152350280e4c5d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3152350280E4C5D6,
        GROUP_NAME,
        "count_rust_wc_3152350280e4c5d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3152350280e4c5d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3152350280e4c5d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3152350280e4c5d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3152350280e4c5d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3152350280e4c5d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3152350280e4c5d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3152350280e4c5d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3152350280e4c5d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3152350280e4c5d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3152350280e4c5d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3152350280e4c5d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3152350280e4c5d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3152350280e4c5d6)]
    fn reference_3152350280e4c5d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3152350280e4c5d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a8728f994708b01f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A8728F994708B01F,
        GROUP_NAME,
        "count_rust_symbol_a_z_a_a8728f994708b01f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a8728f994708b01f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a8728f994708b01f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a8728f994708b01f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a8728f994708b01f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a8728f994708b01f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a8728f994708b01f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a8728f994708b01f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a8728f994708b01f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a8728f994708b01f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a8728f994708b01f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a8728f994708b01f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a8728f994708b01f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a8728f994708b01f)]
    fn rust_a8728f994708b01f(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a8728f994708b01f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8728f994708b01f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8728F994708B01F,
        GROUP_NAME,
        "count_rust_symbol_a_z_a_a8728f994708b01f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8728f994708b01f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8728f994708b01f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8728f994708b01f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8728f994708b01f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8728f994708b01f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8728f994708b01f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8728f994708b01f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8728f994708b01f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8728f994708b01f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8728f994708b01f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8728f994708b01f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8728f994708b01f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8728f994708b01f)]
    fn reference_a8728f994708b01f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8728f994708b01f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6e47ddab4794b95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F6E47DDAB4794B95,
        GROUP_NAME,
        "count_rust_webpack_html_inline_0_f6e47ddab4794b95"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f6e47ddab4794b95)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6e47ddab4794b95)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6e47ddab4794b95)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6e47ddab4794b95)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6e47ddab4794b95)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6e47ddab4794b95)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6e47ddab4794b95)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6e47ddab4794b95)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6e47ddab4794b95)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6e47ddab4794b95)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6e47ddab4794b95)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6e47ddab4794b95)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6e47ddab4794b95)]
    fn rust_f6e47ddab4794b95(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6e47ddab4794b95"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6e47ddab4794b95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6E47DDAB4794B95,
        GROUP_NAME,
        "count_rust_webpack_html_inline_0_f6e47ddab4794b95"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6e47ddab4794b95)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6e47ddab4794b95)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6e47ddab4794b95)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6e47ddab4794b95)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6e47ddab4794b95)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6e47ddab4794b95)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6e47ddab4794b95)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6e47ddab4794b95)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6e47ddab4794b95)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6e47ddab4794b95)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6e47ddab4794b95)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6e47ddab4794b95)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6e47ddab4794b95)]
    fn reference_f6e47ddab4794b95(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6e47ddab4794b95"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9f7dbed766888305(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9F7DBED766888305,
        GROUP_NAME,
        "count_rust_webpack_html_inline_0_9f7dbed766888305"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9f7dbed766888305)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9f7dbed766888305)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9f7dbed766888305)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9f7dbed766888305)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9f7dbed766888305)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9f7dbed766888305)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9f7dbed766888305)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9f7dbed766888305)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9f7dbed766888305)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9f7dbed766888305)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9f7dbed766888305)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9f7dbed766888305)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9f7dbed766888305)]
    fn rust_9f7dbed766888305(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9f7dbed766888305"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9f7dbed766888305(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9F7DBED766888305,
        GROUP_NAME,
        "count_rust_webpack_html_inline_0_9f7dbed766888305"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9f7dbed766888305)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9f7dbed766888305)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9f7dbed766888305)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9f7dbed766888305)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9f7dbed766888305)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9f7dbed766888305)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9f7dbed766888305)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9f7dbed766888305)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9f7dbed766888305)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9f7dbed766888305)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9f7dbed766888305)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9f7dbed766888305)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9f7dbed766888305)]
    fn reference_9f7dbed766888305(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9f7dbed766888305"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a206c5b50bc8288b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A206C5B50BC8288B, GROUP_NAME, "count_rust_wcod_a206c5b50bc8288b")]
    #[bench::empty(args = (0usize), setup = setup_rust_a206c5b50bc8288b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a206c5b50bc8288b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a206c5b50bc8288b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a206c5b50bc8288b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a206c5b50bc8288b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a206c5b50bc8288b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a206c5b50bc8288b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a206c5b50bc8288b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a206c5b50bc8288b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a206c5b50bc8288b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a206c5b50bc8288b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a206c5b50bc8288b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a206c5b50bc8288b)]
    fn rust_a206c5b50bc8288b(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a206c5b50bc8288b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a206c5b50bc8288b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A206C5B50BC8288B,
        GROUP_NAME,
        "count_rust_wcod_a206c5b50bc8288b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a206c5b50bc8288b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a206c5b50bc8288b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a206c5b50bc8288b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a206c5b50bc8288b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a206c5b50bc8288b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a206c5b50bc8288b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a206c5b50bc8288b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a206c5b50bc8288b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a206c5b50bc8288b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a206c5b50bc8288b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a206c5b50bc8288b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a206c5b50bc8288b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a206c5b50bc8288b)]
    fn reference_a206c5b50bc8288b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a206c5b50bc8288b"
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
                criterion::BenchmarkId::new(RUST_3152350280E4C5D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3152350280e4c5d6(regime);
                    bencher.iter(|| rust_3152350280e4c5d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3152350280E4C5D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3152350280e4c5d6(regime);
                    bencher.iter(|| reference_3152350280e4c5d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A8728F994708B01F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a8728f994708b01f(regime);
                    bencher.iter(|| rust_a8728f994708b01f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8728F994708B01F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8728f994708b01f(regime);
                    bencher.iter(|| reference_a8728f994708b01f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6E47DDAB4794B95.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6e47ddab4794b95(regime);
                    bencher.iter(|| rust_f6e47ddab4794b95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6E47DDAB4794B95.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6e47ddab4794b95(regime);
                    bencher.iter(|| reference_f6e47ddab4794b95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9F7DBED766888305.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9f7dbed766888305(regime);
                    bencher.iter(|| rust_9f7dbed766888305(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9F7DBED766888305.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9f7dbed766888305(regime);
                    bencher.iter(|| reference_9f7dbed766888305(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A206C5B50BC8288B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a206c5b50bc8288b(regime);
                    bencher.iter(|| rust_a206c5b50bc8288b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A206C5B50BC8288B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a206c5b50bc8288b(regime);
                    bencher.iter(|| reference_a206c5b50bc8288b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_3152350280E4C5D6 , REFERENCE_3152350280E4C5D6 , RUST_A8728F994708B01F , REFERENCE_A8728F994708B01F , RUST_F6E47DDAB4794B95 , REFERENCE_F6E47DDAB4794B95 , RUST_9F7DBED766888305 , REFERENCE_9F7DBED766888305 , RUST_A206C5B50BC8288B , REFERENCE_A206C5B50BC8288B] , } , } ,);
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
