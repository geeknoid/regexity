//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_capture_ascii_anchored_000";
regexity::regex!(Native0, "($^)", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "($^)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(git\\+)http:$", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(git\\+)http:$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^(output)$", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^(output)$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^(--spacing)\\(", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^(--spacing)\\(", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\b(BREAKING CHANGE)\\b", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\b(BREAKING CHANGE)\\b", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\b(__p \\+=) '' \\+", dialect = JavaScript);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\b(__p \\+=) '' \\+", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
static ENTRIES: [support::Entry; 6usize] = [
    support::Entry {
        local: 0usize,
        index: 516usize,
        id: "4137c4b813054d14",
        pattern: "($^)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
        index: 3065usize,
        id: "ae1b4ab10328bdcd",
        pattern: "(git\\+)http:$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/commands/repo.js",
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
        index: 10241usize,
        id: "79f757ba2773a5eb",
        pattern: "^(output)$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/rollup/rollup/blob/34b8b924c815ec9413d7821f6fd54cc615584a51/src/utils/options/normalizeInputOptions.ts",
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
        index: 8825usize,
        id: "0c205f883f966691",
        pattern: "^(--spacing)\\(",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/utils/infer-data-type.ts",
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
        index: 7625usize,
        id: "d6731e37f288a339",
        pattern: "\\b(BREAKING CHANGE)\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/lib/stats/DefaultStatsPrinterPlugin.js",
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
        index: 7665usize,
        id: "091a1432d117350b",
        pattern: "\\b(__p \\+=) '' \\+",
        engine: "ECMAScript RegExp",
        url: "https://github.com/lodash/lodash/blob/a666ba591064c8011988275790ad7d625279f09c/lodash.js",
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
    fn setup_rust_4137c4b813054d14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4137C4B813054D14,
        GROUP_NAME,
        "count_rust_pattern_4137c4b813054d14"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4137c4b813054d14)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4137c4b813054d14)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4137c4b813054d14)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4137c4b813054d14)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4137c4b813054d14)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4137c4b813054d14)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4137c4b813054d14)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4137c4b813054d14)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4137c4b813054d14)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4137c4b813054d14)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4137c4b813054d14)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4137c4b813054d14)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4137c4b813054d14)]
    fn rust_4137c4b813054d14(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4137c4b813054d14"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4137c4b813054d14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4137C4B813054D14,
        GROUP_NAME,
        "count_rust_pattern_4137c4b813054d14"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4137c4b813054d14)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4137c4b813054d14)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4137c4b813054d14)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4137c4b813054d14)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4137c4b813054d14)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4137c4b813054d14)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4137c4b813054d14)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4137c4b813054d14)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4137c4b813054d14)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4137c4b813054d14)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4137c4b813054d14)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4137c4b813054d14)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4137c4b813054d14)]
    fn reference_4137c4b813054d14(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4137c4b813054d14"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae1b4ab10328bdcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE1B4AB10328BDCD,
        GROUP_NAME,
        "count_rust_git_http_ae1b4ab10328bdcd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae1b4ab10328bdcd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae1b4ab10328bdcd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae1b4ab10328bdcd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae1b4ab10328bdcd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae1b4ab10328bdcd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae1b4ab10328bdcd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae1b4ab10328bdcd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae1b4ab10328bdcd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae1b4ab10328bdcd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae1b4ab10328bdcd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae1b4ab10328bdcd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae1b4ab10328bdcd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae1b4ab10328bdcd)]
    fn rust_ae1b4ab10328bdcd(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae1b4ab10328bdcd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae1b4ab10328bdcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE1B4AB10328BDCD,
        GROUP_NAME,
        "count_rust_git_http_ae1b4ab10328bdcd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae1b4ab10328bdcd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae1b4ab10328bdcd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae1b4ab10328bdcd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae1b4ab10328bdcd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae1b4ab10328bdcd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae1b4ab10328bdcd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae1b4ab10328bdcd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae1b4ab10328bdcd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae1b4ab10328bdcd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae1b4ab10328bdcd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae1b4ab10328bdcd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae1b4ab10328bdcd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae1b4ab10328bdcd)]
    fn reference_ae1b4ab10328bdcd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae1b4ab10328bdcd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79f757ba2773a5eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_79F757BA2773A5EB,
        GROUP_NAME,
        "count_rust_output_79f757ba2773a5eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_79f757ba2773a5eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79f757ba2773a5eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79f757ba2773a5eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79f757ba2773a5eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79f757ba2773a5eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79f757ba2773a5eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79f757ba2773a5eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79f757ba2773a5eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79f757ba2773a5eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79f757ba2773a5eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79f757ba2773a5eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79f757ba2773a5eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79f757ba2773a5eb)]
    fn rust_79f757ba2773a5eb(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79f757ba2773a5eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79f757ba2773a5eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79F757BA2773A5EB,
        GROUP_NAME,
        "count_rust_output_79f757ba2773a5eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79f757ba2773a5eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79f757ba2773a5eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79f757ba2773a5eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79f757ba2773a5eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79f757ba2773a5eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79f757ba2773a5eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79f757ba2773a5eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79f757ba2773a5eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79f757ba2773a5eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79f757ba2773a5eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79f757ba2773a5eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79f757ba2773a5eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79f757ba2773a5eb)]
    fn reference_79f757ba2773a5eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79f757ba2773a5eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c205f883f966691(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0C205F883F966691,
        GROUP_NAME,
        "count_rust_spacing_0c205f883f966691"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0c205f883f966691)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c205f883f966691)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c205f883f966691)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c205f883f966691)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c205f883f966691)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c205f883f966691)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c205f883f966691)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c205f883f966691)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c205f883f966691)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c205f883f966691)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c205f883f966691)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c205f883f966691)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c205f883f966691)]
    fn rust_0c205f883f966691(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c205f883f966691"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c205f883f966691(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C205F883F966691,
        GROUP_NAME,
        "count_rust_spacing_0c205f883f966691"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c205f883f966691)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c205f883f966691)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c205f883f966691)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c205f883f966691)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c205f883f966691)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c205f883f966691)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c205f883f966691)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c205f883f966691)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c205f883f966691)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c205f883f966691)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c205f883f966691)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c205f883f966691)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c205f883f966691)]
    fn reference_0c205f883f966691(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c205f883f966691"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d6731e37f288a339(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D6731E37F288A339,
        GROUP_NAME,
        "count_javascript_b_breaking_change_b_d6731e37f288a339"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d6731e37f288a339)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d6731e37f288a339)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d6731e37f288a339)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d6731e37f288a339)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d6731e37f288a339)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d6731e37f288a339)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d6731e37f288a339)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d6731e37f288a339)]
    #[bench::space_run(args = (8usize), setup = setup_native_d6731e37f288a339)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d6731e37f288a339)]
    #[bench::alternating(args = (10usize), setup = setup_native_d6731e37f288a339)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d6731e37f288a339)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d6731e37f288a339)]
    fn native_d6731e37f288a339(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d6731e37f288a339"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d6731e37f288a339(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D6731E37F288A339,
        GROUP_NAME,
        "count_rust_b_breaking_change_b_d6731e37f288a339"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d6731e37f288a339)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d6731e37f288a339)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d6731e37f288a339)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d6731e37f288a339)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d6731e37f288a339)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d6731e37f288a339)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d6731e37f288a339)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d6731e37f288a339)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d6731e37f288a339)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d6731e37f288a339)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d6731e37f288a339)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d6731e37f288a339)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d6731e37f288a339)]
    fn rust_d6731e37f288a339(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d6731e37f288a339"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6731e37f288a339(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6731E37F288A339,
        GROUP_NAME,
        "count_rust_b_breaking_change_b_d6731e37f288a339"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6731e37f288a339)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6731e37f288a339)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6731e37f288a339)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6731e37f288a339)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6731e37f288a339)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6731e37f288a339)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6731e37f288a339)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6731e37f288a339)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6731e37f288a339)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6731e37f288a339)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6731e37f288a339)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6731e37f288a339)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6731e37f288a339)]
    fn reference_d6731e37f288a339(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6731e37f288a339"
        );
        std::hint::black_box(result)
    }
    fn setup_native_091a1432d117350b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_091A1432D117350B,
        GROUP_NAME,
        "count_javascript_b_p_091a1432d117350b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_091a1432d117350b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_091a1432d117350b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_091a1432d117350b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_091a1432d117350b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_091a1432d117350b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_091a1432d117350b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_091a1432d117350b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_091a1432d117350b)]
    #[bench::space_run(args = (8usize), setup = setup_native_091a1432d117350b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_091a1432d117350b)]
    #[bench::alternating(args = (10usize), setup = setup_native_091a1432d117350b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_091a1432d117350b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_091a1432d117350b)]
    fn native_091a1432d117350b(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_091a1432d117350b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_091a1432d117350b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_091A1432D117350B, GROUP_NAME, "count_rust_b_p_091a1432d117350b")]
    #[bench::empty(args = (0usize), setup = setup_rust_091a1432d117350b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_091a1432d117350b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_091a1432d117350b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_091a1432d117350b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_091a1432d117350b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_091a1432d117350b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_091a1432d117350b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_091a1432d117350b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_091a1432d117350b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_091a1432d117350b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_091a1432d117350b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_091a1432d117350b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_091a1432d117350b)]
    fn rust_091a1432d117350b(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_091a1432d117350b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_091a1432d117350b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_091A1432D117350B,
        GROUP_NAME,
        "count_rust_b_p_091a1432d117350b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_091a1432d117350b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_091a1432d117350b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_091a1432d117350b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_091a1432d117350b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_091a1432d117350b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_091a1432d117350b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_091a1432d117350b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_091a1432d117350b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_091a1432d117350b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_091a1432d117350b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_091a1432d117350b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_091a1432d117350b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_091a1432d117350b)]
    fn reference_091a1432d117350b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_091a1432d117350b"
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
                criterion::BenchmarkId::new(RUST_4137C4B813054D14.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4137c4b813054d14(regime);
                    bencher.iter(|| rust_4137c4b813054d14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4137C4B813054D14.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4137c4b813054d14(regime);
                    bencher.iter(|| reference_4137c4b813054d14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE1B4AB10328BDCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae1b4ab10328bdcd(regime);
                    bencher.iter(|| rust_ae1b4ab10328bdcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE1B4AB10328BDCD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae1b4ab10328bdcd(regime);
                    bencher.iter(|| reference_ae1b4ab10328bdcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79F757BA2773A5EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79f757ba2773a5eb(regime);
                    bencher.iter(|| rust_79f757ba2773a5eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79F757BA2773A5EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79f757ba2773a5eb(regime);
                    bencher.iter(|| reference_79f757ba2773a5eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C205F883F966691.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c205f883f966691(regime);
                    bencher.iter(|| rust_0c205f883f966691(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C205F883F966691.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c205f883f966691(regime);
                    bencher.iter(|| reference_0c205f883f966691(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D6731E37F288A339.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d6731e37f288a339(regime);
                    bencher.iter(|| native_d6731e37f288a339(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D6731E37F288A339.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d6731e37f288a339(regime);
                    bencher.iter(|| rust_d6731e37f288a339(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6731E37F288A339.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6731e37f288a339(regime);
                    bencher.iter(|| reference_d6731e37f288a339(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_091A1432D117350B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_091a1432d117350b(regime);
                    bencher.iter(|| native_091a1432d117350b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_091A1432D117350B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_091a1432d117350b(regime);
                    bencher.iter(|| rust_091a1432d117350b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_091A1432D117350B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_091a1432d117350b(regime);
                    bencher.iter(|| reference_091a1432d117350b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_4137C4B813054D14 , REFERENCE_4137C4B813054D14 , RUST_AE1B4AB10328BDCD , REFERENCE_AE1B4AB10328BDCD , RUST_79F757BA2773A5EB , REFERENCE_79F757BA2773A5EB , RUST_0C205F883F966691 , REFERENCE_0C205F883F966691 , NATIVE_D6731E37F288A339 , RUST_D6731E37F288A339 , REFERENCE_D6731E37F288A339 , NATIVE_091A1432D117350B , RUST_091A1432D117350B , REFERENCE_091A1432D117350B] , } , } ,);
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
