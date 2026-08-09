//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_alternation_ascii_002";
regexity::regex!(Native0, "source|plugin|config", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "source|plugin|config", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\)\\(|\\(|\\)", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\)\\(|\\(|\\)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "float|int|uint|bool", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "float|int|uint|bool", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "E404|No match found|No matching version|notarget",
    dialect = JavaScript
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "E404|No match found|No matching version|notarget",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "url\\(|src\\(|image\\(|image-set\\(",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "url\\(|src\\(|image\\(|image-set\\(", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "`|const|let|=>|\\.\\.\\.", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "`|const|let|=>|\\.\\.\\.", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
static ENTRIES: [support::Entry; 6usize] = [
    support::Entry {
        local: 0usize,
        index: 13749usize,
        id: "afb641d2015bed4b",
        pattern: "source|plugin|config",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/%40tailwindcss-postcss/src/postcss-fix-relative-paths/index.ts",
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
        index: 6552usize,
        id: "f707d6d2f0ef0995",
        pattern: "\\)\\(|\\(|\\)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/deps/path/src/index.ts",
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
        index: 13293usize,
        id: "2c101032d5271c94",
        pattern: "float|int|uint|bool",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/src/nodes/core/NodeUtils.js",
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
        index: 4814usize,
        id: "3b52c121a9c6327e",
        pattern: "E404|No match found|No matching version|notarget",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vuejs/core/blob/e2bede96134f757aad5c5b33ac9be055022dbfc8/scripts/release.js",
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
        index: 13859usize,
        id: "b312984520271625",
        pattern: "url\\(|src\\(|image\\(|image-set\\(",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/html/HtmlParser.js",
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
        index: 13044usize,
        id: "acb3ddb73254faaa",
        pattern: "`|const|let|=>|\\.\\.\\.",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-runtime-code.js",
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
    fn setup_rust_afb641d2015bed4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AFB641D2015BED4B,
        GROUP_NAME,
        "count_rust_source_plugin_config_afb641d2015bed4b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_afb641d2015bed4b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_afb641d2015bed4b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_afb641d2015bed4b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_afb641d2015bed4b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_afb641d2015bed4b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_afb641d2015bed4b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_afb641d2015bed4b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_afb641d2015bed4b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_afb641d2015bed4b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_afb641d2015bed4b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_afb641d2015bed4b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_afb641d2015bed4b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_afb641d2015bed4b)]
    fn rust_afb641d2015bed4b(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_afb641d2015bed4b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_afb641d2015bed4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AFB641D2015BED4B,
        GROUP_NAME,
        "count_rust_source_plugin_config_afb641d2015bed4b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_afb641d2015bed4b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_afb641d2015bed4b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_afb641d2015bed4b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_afb641d2015bed4b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_afb641d2015bed4b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_afb641d2015bed4b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_afb641d2015bed4b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_afb641d2015bed4b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_afb641d2015bed4b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_afb641d2015bed4b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_afb641d2015bed4b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_afb641d2015bed4b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_afb641d2015bed4b)]
    fn reference_afb641d2015bed4b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_afb641d2015bed4b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f707d6d2f0ef0995(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F707D6D2F0EF0995,
        GROUP_NAME,
        "count_rust_pattern_f707d6d2f0ef0995"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f707d6d2f0ef0995)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f707d6d2f0ef0995)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f707d6d2f0ef0995)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f707d6d2f0ef0995)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f707d6d2f0ef0995)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f707d6d2f0ef0995)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f707d6d2f0ef0995)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f707d6d2f0ef0995)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f707d6d2f0ef0995)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f707d6d2f0ef0995)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f707d6d2f0ef0995)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f707d6d2f0ef0995)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f707d6d2f0ef0995)]
    fn rust_f707d6d2f0ef0995(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f707d6d2f0ef0995"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f707d6d2f0ef0995(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F707D6D2F0EF0995,
        GROUP_NAME,
        "count_rust_pattern_f707d6d2f0ef0995"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f707d6d2f0ef0995)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f707d6d2f0ef0995)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f707d6d2f0ef0995)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f707d6d2f0ef0995)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f707d6d2f0ef0995)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f707d6d2f0ef0995)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f707d6d2f0ef0995)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f707d6d2f0ef0995)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f707d6d2f0ef0995)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f707d6d2f0ef0995)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f707d6d2f0ef0995)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f707d6d2f0ef0995)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f707d6d2f0ef0995)]
    fn reference_f707d6d2f0ef0995(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f707d6d2f0ef0995"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2c101032d5271c94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2C101032D5271C94,
        GROUP_NAME,
        "count_rust_float_int_uint_bool_2c101032d5271c94"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2c101032d5271c94)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2c101032d5271c94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2c101032d5271c94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2c101032d5271c94)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2c101032d5271c94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2c101032d5271c94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2c101032d5271c94)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2c101032d5271c94)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2c101032d5271c94)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2c101032d5271c94)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2c101032d5271c94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2c101032d5271c94)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2c101032d5271c94)]
    fn rust_2c101032d5271c94(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2c101032d5271c94"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2c101032d5271c94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2C101032D5271C94,
        GROUP_NAME,
        "count_rust_float_int_uint_bool_2c101032d5271c94"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2c101032d5271c94)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2c101032d5271c94)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2c101032d5271c94)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2c101032d5271c94)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2c101032d5271c94)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2c101032d5271c94)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2c101032d5271c94)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2c101032d5271c94)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2c101032d5271c94)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2c101032d5271c94)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2c101032d5271c94)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2c101032d5271c94)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2c101032d5271c94)]
    fn reference_2c101032d5271c94(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2c101032d5271c94"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3b52c121a9c6327e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3B52C121A9C6327E,
        GROUP_NAME,
        "count_rust_e404_no_match_found_3b52c121a9c6327e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3b52c121a9c6327e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3b52c121a9c6327e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3b52c121a9c6327e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3b52c121a9c6327e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3b52c121a9c6327e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3b52c121a9c6327e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3b52c121a9c6327e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3b52c121a9c6327e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3b52c121a9c6327e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3b52c121a9c6327e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3b52c121a9c6327e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3b52c121a9c6327e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3b52c121a9c6327e)]
    fn rust_3b52c121a9c6327e(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3b52c121a9c6327e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b52c121a9c6327e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B52C121A9C6327E,
        GROUP_NAME,
        "count_rust_e404_no_match_found_3b52c121a9c6327e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b52c121a9c6327e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b52c121a9c6327e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b52c121a9c6327e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b52c121a9c6327e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b52c121a9c6327e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b52c121a9c6327e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b52c121a9c6327e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b52c121a9c6327e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b52c121a9c6327e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b52c121a9c6327e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b52c121a9c6327e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b52c121a9c6327e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b52c121a9c6327e)]
    fn reference_3b52c121a9c6327e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b52c121a9c6327e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b312984520271625(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B312984520271625,
        GROUP_NAME,
        "count_rust_url_src_image_image_b312984520271625"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b312984520271625)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b312984520271625)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b312984520271625)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b312984520271625)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b312984520271625)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b312984520271625)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b312984520271625)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b312984520271625)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b312984520271625)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b312984520271625)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b312984520271625)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b312984520271625)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b312984520271625)]
    fn rust_b312984520271625(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b312984520271625"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b312984520271625(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B312984520271625,
        GROUP_NAME,
        "count_rust_url_src_image_image_b312984520271625"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b312984520271625)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b312984520271625)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b312984520271625)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b312984520271625)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b312984520271625)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b312984520271625)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b312984520271625)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b312984520271625)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b312984520271625)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b312984520271625)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b312984520271625)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b312984520271625)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b312984520271625)]
    fn reference_b312984520271625(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b312984520271625"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_acb3ddb73254faaa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ACB3DDB73254FAAA,
        GROUP_NAME,
        "count_rust_const_let_acb3ddb73254faaa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_acb3ddb73254faaa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_acb3ddb73254faaa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_acb3ddb73254faaa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_acb3ddb73254faaa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_acb3ddb73254faaa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_acb3ddb73254faaa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_acb3ddb73254faaa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_acb3ddb73254faaa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_acb3ddb73254faaa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_acb3ddb73254faaa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_acb3ddb73254faaa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_acb3ddb73254faaa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_acb3ddb73254faaa)]
    fn rust_acb3ddb73254faaa(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_acb3ddb73254faaa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_acb3ddb73254faaa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ACB3DDB73254FAAA,
        GROUP_NAME,
        "count_rust_const_let_acb3ddb73254faaa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_acb3ddb73254faaa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_acb3ddb73254faaa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_acb3ddb73254faaa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_acb3ddb73254faaa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_acb3ddb73254faaa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_acb3ddb73254faaa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_acb3ddb73254faaa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_acb3ddb73254faaa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_acb3ddb73254faaa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_acb3ddb73254faaa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_acb3ddb73254faaa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_acb3ddb73254faaa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_acb3ddb73254faaa)]
    fn reference_acb3ddb73254faaa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_acb3ddb73254faaa"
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
                criterion::BenchmarkId::new(RUST_AFB641D2015BED4B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_afb641d2015bed4b(regime);
                    bencher.iter(|| rust_afb641d2015bed4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AFB641D2015BED4B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_afb641d2015bed4b(regime);
                    bencher.iter(|| reference_afb641d2015bed4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F707D6D2F0EF0995.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f707d6d2f0ef0995(regime);
                    bencher.iter(|| rust_f707d6d2f0ef0995(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F707D6D2F0EF0995.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f707d6d2f0ef0995(regime);
                    bencher.iter(|| reference_f707d6d2f0ef0995(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2C101032D5271C94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2c101032d5271c94(regime);
                    bencher.iter(|| rust_2c101032d5271c94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2C101032D5271C94.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2c101032d5271c94(regime);
                    bencher.iter(|| reference_2c101032d5271c94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3B52C121A9C6327E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3b52c121a9c6327e(regime);
                    bencher.iter(|| rust_3b52c121a9c6327e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B52C121A9C6327E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b52c121a9c6327e(regime);
                    bencher.iter(|| reference_3b52c121a9c6327e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B312984520271625.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b312984520271625(regime);
                    bencher.iter(|| rust_b312984520271625(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B312984520271625.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b312984520271625(regime);
                    bencher.iter(|| reference_b312984520271625(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ACB3DDB73254FAAA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_acb3ddb73254faaa(regime);
                    bencher.iter(|| rust_acb3ddb73254faaa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ACB3DDB73254FAAA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_acb3ddb73254faaa(regime);
                    bencher.iter(|| reference_acb3ddb73254faaa(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_AFB641D2015BED4B , REFERENCE_AFB641D2015BED4B , RUST_F707D6D2F0EF0995 , REFERENCE_F707D6D2F0EF0995 , RUST_2C101032D5271C94 , REFERENCE_2C101032D5271C94 , RUST_3B52C121A9C6327E , REFERENCE_3B52C121A9C6327E , RUST_B312984520271625 , REFERENCE_B312984520271625 , RUST_ACB3DDB73254FAAA , REFERENCE_ACB3DDB73254FAAA] , } , } ,);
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
