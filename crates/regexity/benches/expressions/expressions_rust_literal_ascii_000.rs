//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_literal_ascii_000";
regexity::regex!(Native0, "needle", dialect = Rust);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "hi", dialect = Rust);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "literal string", dialect = Rust);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "\\[endif]", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "outside-secret", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "a", dialect = Rust);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "\\{libc\\}", dialect = Rust);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
static ENTRIES: [support::Entry; 7usize] = [
    support::Entry {
        local: 0usize,
        index: 14372usize,
        id: "001a35dedbb8e762",
        pattern: "needle",
        engine: "Rust regex",
        url: "https://github.com/vinhjaxt/CodexBridge/blob/1eb7658d5f6e772f1cb50204c07d7e78d7a98013/src/tools/search.rs#L585",
        dialect: "rust",
        native: Some(native_count_0),
        rust: Some(native_count_0),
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
        index: 14694usize,
        id: "08ba5f07b55ec3da",
        pattern: "hi",
        engine: "Rust regex",
        url: "https://github.com/tu10ng/bspterm/blob/14a098f08f890408e91283e91578d64626ad0bc6/crates/bspterm/src/visual_test_runner.rs#L2247",
        dialect: "rust",
        native: Some(native_count_1),
        rust: Some(native_count_1),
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
        index: 14877usize,
        id: "56f69fcec999864d",
        pattern: "literal string",
        engine: "Rust regex",
        url: "https://github.com/github/codeql/blob/fa8a2870208efa9356e13adef583e9ef43c70717/rust/ql/test/query-tests/security/CWE-020/main.rs#L27",
        dialect: "rust",
        native: Some(native_count_2),
        rust: Some(native_count_2),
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
        index: 7438usize,
        id: "7448343c0c8c0d61",
        pattern: "\\[endif]",
        engine: "Rust regex",
        url: "https://github.com/swc-project/swc/blob/b4d11a99fd79c54486a9466c1477a9eb0e07b443/bindings/binding_html_node/src/lib.rs#L194",
        dialect: "rust",
        native: Some(native_count_3),
        rust: Some(native_count_3),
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
        index: 14373usize,
        id: "8d273725cc3fc3cb",
        pattern: "outside-secret",
        engine: "Rust regex",
        url: "https://github.com/vinhjaxt/CodexBridge/blob/1eb7658d5f6e772f1cb50204c07d7e78d7a98013/src/tools/search.rs#L1094",
        dialect: "rust",
        native: Some(native_count_4),
        rust: Some(native_count_4),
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
        index: 14005usize,
        id: "af63dc4c8601ec8c",
        pattern: "a",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/turbopack/crates/turbo-esregex/src/lib.rs#L384",
        dialect: "rust",
        native: Some(native_count_5),
        rust: Some(native_count_5),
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
        index: 14120usize,
        id: "db8ce8e71a1438cf",
        pattern: "\\{libc\\}",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/turbopack/crates/turbopack-resolve/src/node_native_binding.rs#L98",
        dialect: "rust",
        native: Some(native_count_6),
        rust: Some(native_count_6),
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
    fn setup_native_001a35dedbb8e762(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_001A35DEDBB8E762,
        GROUP_NAME,
        "count_rust_needle_001a35dedbb8e762"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_001a35dedbb8e762)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_001a35dedbb8e762)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_001a35dedbb8e762)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_001a35dedbb8e762)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_001a35dedbb8e762)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_001a35dedbb8e762)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_001a35dedbb8e762)]
    #[bench::zero_run(args = (7usize), setup = setup_native_001a35dedbb8e762)]
    #[bench::space_run(args = (8usize), setup = setup_native_001a35dedbb8e762)]
    #[bench::newline_run(args = (9usize), setup = setup_native_001a35dedbb8e762)]
    #[bench::alternating(args = (10usize), setup = setup_native_001a35dedbb8e762)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_001a35dedbb8e762)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_001a35dedbb8e762)]
    fn native_001a35dedbb8e762(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_001a35dedbb8e762"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_001a35dedbb8e762(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_001A35DEDBB8E762,
        GROUP_NAME,
        "count_rust_needle_001a35dedbb8e762"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_001a35dedbb8e762)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_001a35dedbb8e762)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_001a35dedbb8e762)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_001a35dedbb8e762)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_001a35dedbb8e762)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_001a35dedbb8e762)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_001a35dedbb8e762)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_001a35dedbb8e762)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_001a35dedbb8e762)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_001a35dedbb8e762)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_001a35dedbb8e762)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_001a35dedbb8e762)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_001a35dedbb8e762)]
    fn reference_001a35dedbb8e762(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_001a35dedbb8e762"
        );
        std::hint::black_box(result)
    }
    fn setup_native_08ba5f07b55ec3da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_08BA5F07B55EC3DA, GROUP_NAME, "count_rust_hi_08ba5f07b55ec3da")]
    #[bench::empty(args = (0usize), setup = setup_native_08ba5f07b55ec3da)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_08ba5f07b55ec3da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_08ba5f07b55ec3da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_08ba5f07b55ec3da)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_08ba5f07b55ec3da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_08ba5f07b55ec3da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_08ba5f07b55ec3da)]
    #[bench::zero_run(args = (7usize), setup = setup_native_08ba5f07b55ec3da)]
    #[bench::space_run(args = (8usize), setup = setup_native_08ba5f07b55ec3da)]
    #[bench::newline_run(args = (9usize), setup = setup_native_08ba5f07b55ec3da)]
    #[bench::alternating(args = (10usize), setup = setup_native_08ba5f07b55ec3da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_08ba5f07b55ec3da)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_08ba5f07b55ec3da)]
    fn native_08ba5f07b55ec3da(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_08ba5f07b55ec3da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08ba5f07b55ec3da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08BA5F07B55EC3DA,
        GROUP_NAME,
        "count_rust_hi_08ba5f07b55ec3da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08ba5f07b55ec3da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08ba5f07b55ec3da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08ba5f07b55ec3da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08ba5f07b55ec3da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08ba5f07b55ec3da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08ba5f07b55ec3da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08ba5f07b55ec3da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08ba5f07b55ec3da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08ba5f07b55ec3da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08ba5f07b55ec3da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08ba5f07b55ec3da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08ba5f07b55ec3da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08ba5f07b55ec3da)]
    fn reference_08ba5f07b55ec3da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08ba5f07b55ec3da"
        );
        std::hint::black_box(result)
    }
    fn setup_native_56f69fcec999864d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_56F69FCEC999864D,
        GROUP_NAME,
        "count_rust_literal_string_56f69fcec999864d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_56f69fcec999864d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_56f69fcec999864d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_56f69fcec999864d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_56f69fcec999864d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_56f69fcec999864d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_56f69fcec999864d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_56f69fcec999864d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_56f69fcec999864d)]
    #[bench::space_run(args = (8usize), setup = setup_native_56f69fcec999864d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_56f69fcec999864d)]
    #[bench::alternating(args = (10usize), setup = setup_native_56f69fcec999864d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_56f69fcec999864d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_56f69fcec999864d)]
    fn native_56f69fcec999864d(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_56f69fcec999864d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56f69fcec999864d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56F69FCEC999864D,
        GROUP_NAME,
        "count_rust_literal_string_56f69fcec999864d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56f69fcec999864d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56f69fcec999864d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56f69fcec999864d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56f69fcec999864d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56f69fcec999864d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56f69fcec999864d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56f69fcec999864d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56f69fcec999864d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56f69fcec999864d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56f69fcec999864d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56f69fcec999864d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56f69fcec999864d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56f69fcec999864d)]
    fn reference_56f69fcec999864d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56f69fcec999864d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7448343c0c8c0d61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7448343C0C8C0D61,
        GROUP_NAME,
        "count_rust_endif_7448343c0c8c0d61"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7448343c0c8c0d61)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7448343c0c8c0d61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7448343c0c8c0d61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7448343c0c8c0d61)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7448343c0c8c0d61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7448343c0c8c0d61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7448343c0c8c0d61)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7448343c0c8c0d61)]
    #[bench::space_run(args = (8usize), setup = setup_native_7448343c0c8c0d61)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7448343c0c8c0d61)]
    #[bench::alternating(args = (10usize), setup = setup_native_7448343c0c8c0d61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7448343c0c8c0d61)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7448343c0c8c0d61)]
    fn native_7448343c0c8c0d61(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7448343c0c8c0d61"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7448343c0c8c0d61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7448343C0C8C0D61,
        GROUP_NAME,
        "count_rust_endif_7448343c0c8c0d61"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7448343c0c8c0d61)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7448343c0c8c0d61)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7448343c0c8c0d61)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7448343c0c8c0d61)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7448343c0c8c0d61)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7448343c0c8c0d61)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7448343c0c8c0d61)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7448343c0c8c0d61)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7448343c0c8c0d61)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7448343c0c8c0d61)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7448343c0c8c0d61)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7448343c0c8c0d61)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7448343c0c8c0d61)]
    fn reference_7448343c0c8c0d61(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7448343c0c8c0d61"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8d273725cc3fc3cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8D273725CC3FC3CB,
        GROUP_NAME,
        "count_rust_outside_secret_8d273725cc3fc3cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8d273725cc3fc3cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8d273725cc3fc3cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8d273725cc3fc3cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8d273725cc3fc3cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8d273725cc3fc3cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8d273725cc3fc3cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8d273725cc3fc3cb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8d273725cc3fc3cb)]
    #[bench::space_run(args = (8usize), setup = setup_native_8d273725cc3fc3cb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8d273725cc3fc3cb)]
    #[bench::alternating(args = (10usize), setup = setup_native_8d273725cc3fc3cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8d273725cc3fc3cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8d273725cc3fc3cb)]
    fn native_8d273725cc3fc3cb(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8d273725cc3fc3cb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d273725cc3fc3cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D273725CC3FC3CB,
        GROUP_NAME,
        "count_rust_outside_secret_8d273725cc3fc3cb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d273725cc3fc3cb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d273725cc3fc3cb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d273725cc3fc3cb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d273725cc3fc3cb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d273725cc3fc3cb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d273725cc3fc3cb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d273725cc3fc3cb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d273725cc3fc3cb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d273725cc3fc3cb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d273725cc3fc3cb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d273725cc3fc3cb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d273725cc3fc3cb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d273725cc3fc3cb)]
    fn reference_8d273725cc3fc3cb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d273725cc3fc3cb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af63dc4c8601ec8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_AF63DC4C8601EC8C, GROUP_NAME, "count_rust_a_af63dc4c8601ec8c")]
    #[bench::empty(args = (0usize), setup = setup_native_af63dc4c8601ec8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af63dc4c8601ec8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af63dc4c8601ec8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af63dc4c8601ec8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af63dc4c8601ec8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af63dc4c8601ec8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af63dc4c8601ec8c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af63dc4c8601ec8c)]
    #[bench::space_run(args = (8usize), setup = setup_native_af63dc4c8601ec8c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af63dc4c8601ec8c)]
    #[bench::alternating(args = (10usize), setup = setup_native_af63dc4c8601ec8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af63dc4c8601ec8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af63dc4c8601ec8c)]
    fn native_af63dc4c8601ec8c(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af63dc4c8601ec8c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af63dc4c8601ec8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF63DC4C8601EC8C,
        GROUP_NAME,
        "count_rust_a_af63dc4c8601ec8c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af63dc4c8601ec8c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af63dc4c8601ec8c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af63dc4c8601ec8c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af63dc4c8601ec8c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af63dc4c8601ec8c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af63dc4c8601ec8c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af63dc4c8601ec8c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af63dc4c8601ec8c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af63dc4c8601ec8c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af63dc4c8601ec8c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af63dc4c8601ec8c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af63dc4c8601ec8c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af63dc4c8601ec8c)]
    fn reference_af63dc4c8601ec8c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af63dc4c8601ec8c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_db8ce8e71a1438cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DB8CE8E71A1438CF,
        GROUP_NAME,
        "count_rust_libc_db8ce8e71a1438cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_db8ce8e71a1438cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_db8ce8e71a1438cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_db8ce8e71a1438cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_db8ce8e71a1438cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_db8ce8e71a1438cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_db8ce8e71a1438cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_db8ce8e71a1438cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_db8ce8e71a1438cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_db8ce8e71a1438cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_db8ce8e71a1438cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_db8ce8e71a1438cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_db8ce8e71a1438cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_db8ce8e71a1438cf)]
    fn native_db8ce8e71a1438cf(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_db8ce8e71a1438cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db8ce8e71a1438cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB8CE8E71A1438CF,
        GROUP_NAME,
        "count_rust_libc_db8ce8e71a1438cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db8ce8e71a1438cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db8ce8e71a1438cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db8ce8e71a1438cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db8ce8e71a1438cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db8ce8e71a1438cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db8ce8e71a1438cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db8ce8e71a1438cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db8ce8e71a1438cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db8ce8e71a1438cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db8ce8e71a1438cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db8ce8e71a1438cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db8ce8e71a1438cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db8ce8e71a1438cf)]
    fn reference_db8ce8e71a1438cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db8ce8e71a1438cf"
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
                criterion::BenchmarkId::new(NATIVE_001A35DEDBB8E762.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_001a35dedbb8e762(regime);
                    bencher.iter(|| native_001a35dedbb8e762(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_001A35DEDBB8E762.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_001a35dedbb8e762(regime);
                    bencher.iter(|| reference_001a35dedbb8e762(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_08BA5F07B55EC3DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_08ba5f07b55ec3da(regime);
                    bencher.iter(|| native_08ba5f07b55ec3da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08BA5F07B55EC3DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08ba5f07b55ec3da(regime);
                    bencher.iter(|| reference_08ba5f07b55ec3da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_56F69FCEC999864D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_56f69fcec999864d(regime);
                    bencher.iter(|| native_56f69fcec999864d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56F69FCEC999864D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56f69fcec999864d(regime);
                    bencher.iter(|| reference_56f69fcec999864d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7448343C0C8C0D61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7448343c0c8c0d61(regime);
                    bencher.iter(|| native_7448343c0c8c0d61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7448343C0C8C0D61.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7448343c0c8c0d61(regime);
                    bencher.iter(|| reference_7448343c0c8c0d61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8D273725CC3FC3CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8d273725cc3fc3cb(regime);
                    bencher.iter(|| native_8d273725cc3fc3cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D273725CC3FC3CB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d273725cc3fc3cb(regime);
                    bencher.iter(|| reference_8d273725cc3fc3cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF63DC4C8601EC8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af63dc4c8601ec8c(regime);
                    bencher.iter(|| native_af63dc4c8601ec8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF63DC4C8601EC8C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af63dc4c8601ec8c(regime);
                    bencher.iter(|| reference_af63dc4c8601ec8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DB8CE8E71A1438CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_db8ce8e71a1438cf(regime);
                    bencher.iter(|| native_db8ce8e71a1438cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB8CE8E71A1438CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db8ce8e71a1438cf(regime);
                    bencher.iter(|| reference_db8ce8e71a1438cf(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_001A35DEDBB8E762 , REFERENCE_001A35DEDBB8E762 , NATIVE_08BA5F07B55EC3DA , REFERENCE_08BA5F07B55EC3DA , NATIVE_56F69FCEC999864D , REFERENCE_56F69FCEC999864D , NATIVE_7448343C0C8C0D61 , REFERENCE_7448343C0C8C0D61 , NATIVE_8D273725CC3FC3CB , REFERENCE_8D273725CC3FC3CB , NATIVE_AF63DC4C8601EC8C , REFERENCE_AF63DC4C8601EC8C , NATIVE_DB8CE8E71A1438CF , REFERENCE_DB8CE8E71A1438CF] , } , } ,);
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
