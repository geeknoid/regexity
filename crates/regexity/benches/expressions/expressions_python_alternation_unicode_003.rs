//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_alternation_unicode_003";
regexity::regex!(Native0, "html.?test|injection.?test", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "html.?test|injection.?test", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "create (?:an )?issue.*(?:nearai|ironclaw)|issue in nearai/ironclaw",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "create (?:an )?issue.*(?:nearai|ironclaw)|issue in nearai/ironclaw",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "\\r\\n[^ \\t]|\\r[^ \\n\\t]|\\n[^ \\t]",
    dialect = Python
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "\\r\\n[^ \\t]|\\r[^ \\n\\t]|\\n[^ \\t]",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "setup.py|reap_dbs.py", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "setup.py|reap_dbs.py", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "[\\r\\n]+|\\s{2,}", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "[\\r\\n]+|\\s{2,}", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "\\r\\n|[\\n\\r\\v\\f\\x1c\\x1d\\x1e\\x85\\u2028\\u2029]",
    dialect = Python
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "\\r\\n|[\\n\\r\\v\\f\\x1c\\x1d\\x1e\\x85\\u2028\\u2029]",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "user denied action|user denied tool|denied:\\s*",
    dialect = Python
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "user denied action|user denied tool|denied:\\s*",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "portfolio|defi|rebalance|yield.*positions",
    dialect = Python
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "portfolio|defi|rebalance|yield.*positions",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "<\\|startoftext\\|>|<\\|endoftext\\|>|'s|'t|'re|'ve|'m|'ll|'d|[\\p{L}]+|[\\p{N}]|[^\\s\\p{L}\\p{N}]+",
    dialect = Python
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "<\\|startoftext\\|>|<\\|endoftext\\|>|'s|'t|'re|'ve|'m|'ll|'d|[\\p{L}]+|[\\p{N}]|[^\\s\\p{L}\\p{N}]+",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "⸻|%E2%B8%BB", dialect = Python);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "⸻|%E2%B8%BB", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "LEFT§=§6yz|ab5§=§RIGHT", dialect = Python);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "LEFT§=§6yz|ab5§=§RIGHT", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
static ENTRIES: [support::Entry; 11usize] = [
    support::Entry {
        local: 0usize,
        index: 15217usize,
        id: "445638967b32ffc9",
        pattern: "html.?test|injection.?test",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L104",
        dialect: "python",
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
        index: 15255usize,
        id: "218e23231b4e8a4d",
        pattern: "create (?:an )?issue.*(?:nearai|ironclaw)|issue in nearai/ironclaw",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L786",
        dialect: "python",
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
        index: 8138usize,
        id: "6ca6efb08c675bfd",
        pattern: "\\r\\n[^ \\t]|\\r[^ \\n\\t]|\\n[^ \\t]",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/email/generator.py#L24",
        dialect: "python",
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
        index: 13739usize,
        id: "728d97eadb999a1a",
        pattern: "setup.py|reap_dbs.py",
        engine: "Python re",
        url: "https://github.com/sqlalchemy/sqlalchemy/blob/0770f6e96ba40b192837d5191dd95e9a5838cef3/tools/format_docs_code.py#L36",
        dialect: "python",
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
        index: 5717usize,
        id: "e9eb349cf3b8676d",
        pattern: "[\\r\\n]+|\\s{2,}",
        engine: "Python re",
        url: "https://github.com/pandas-dev/pandas/blob/6eba694f5d8555717aea3acca35869537ba4856b/pandas/io/html.py#L66",
        dialect: "python",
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
        index: 8140usize,
        id: "46a7457db0a30226",
        pattern: "\\r\\n|[\\n\\r\\v\\f\\x1c\\x1d\\x1e\\x85\\u2028\\u2029]",
        engine: "Python re",
        url: "https://github.com/pypa/pip/blob/6154f1191dcc7c4bc32f69e4ad10602a1de4d098/src/pip/_vendor/packaging/metadata.py#L314",
        dialect: "python",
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
        index: 15178usize,
        id: "dcbd0dc480e12c99",
        pattern: "user denied action|user denied tool|denied:\\s*",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L24",
        dialect: "python",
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
        index: 15214usize,
        id: "20e73bcada79ab07",
        pattern: "portfolio|defi|rebalance|yield.*positions",
        engine: "Python re",
        url: "https://github.com/nearai/ironclaw/blob/94b7187e16d0e48a64a3cd41f6a8153f3660137a/tests/e2e/mock_llm.py#L96",
        dialect: "python",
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
        index: 15003usize,
        id: "af867ea6bc2940be",
        pattern: "<\\|startoftext\\|>|<\\|endoftext\\|>|'s|'t|'re|'ve|'m|'ll|'d|[\\p{L}]+|[\\p{N}]|[^\\s\\p{L}\\p{N}]+",
        engine: "Python regex",
        url: "https://github.com/NVlabs/GroupViT/blob/13b786155a1dfffe4703f40d028c92be58e1178d/datasets/tokenizer.py#L104",
        dialect: "python",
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
        index: 14916usize,
        id: "845052b28c467fc0",
        pattern: "⸻|%E2%B8%BB",
        engine: "Python re",
        url: "https://github.com/jamalex/notion-py/blob/f31081edef26882298eb0c31cf023e810a2a9a09/notion/markdown.py#L209",
        dialect: "python",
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
        index: 4927usize,
        id: "bf75de83f44799f5",
        pattern: "LEFT§=§6yz|ab5§=§RIGHT",
        engine: "Python re",
        url: "https://github.com/pandas-dev/pandas/blob/6eba694f5d8555717aea3acca35869537ba4856b/pandas/io/formats/style_render.py#L2645",
        dialect: "python",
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
];
mod measurements {
    use super::*;
    fn setup_rust_445638967b32ffc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_445638967B32FFC9,
        GROUP_NAME,
        "count_rust_html_test_injection_test_445638967b32ffc9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_445638967b32ffc9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_445638967b32ffc9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_445638967b32ffc9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_445638967b32ffc9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_445638967b32ffc9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_445638967b32ffc9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_445638967b32ffc9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_445638967b32ffc9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_445638967b32ffc9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_445638967b32ffc9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_445638967b32ffc9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_445638967b32ffc9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_445638967b32ffc9)]
    fn rust_445638967b32ffc9(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_445638967b32ffc9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_445638967b32ffc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_445638967B32FFC9,
        GROUP_NAME,
        "count_rust_html_test_injection_test_445638967b32ffc9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_445638967b32ffc9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_445638967b32ffc9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_445638967b32ffc9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_445638967b32ffc9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_445638967b32ffc9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_445638967b32ffc9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_445638967b32ffc9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_445638967b32ffc9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_445638967b32ffc9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_445638967b32ffc9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_445638967b32ffc9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_445638967b32ffc9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_445638967b32ffc9)]
    fn reference_445638967b32ffc9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_445638967b32ffc9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_218e23231b4e8a4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_218E23231B4E8A4D,
        GROUP_NAME,
        "count_rust_create_an_issue_nearai_218e23231b4e8a4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_218e23231b4e8a4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_218e23231b4e8a4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_218e23231b4e8a4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_218e23231b4e8a4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_218e23231b4e8a4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_218e23231b4e8a4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_218e23231b4e8a4d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_218e23231b4e8a4d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_218e23231b4e8a4d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_218e23231b4e8a4d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_218e23231b4e8a4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_218e23231b4e8a4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_218e23231b4e8a4d)]
    fn rust_218e23231b4e8a4d(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_218e23231b4e8a4d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_218e23231b4e8a4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_218E23231B4E8A4D,
        GROUP_NAME,
        "count_rust_create_an_issue_nearai_218e23231b4e8a4d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_218e23231b4e8a4d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_218e23231b4e8a4d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_218e23231b4e8a4d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_218e23231b4e8a4d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_218e23231b4e8a4d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_218e23231b4e8a4d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_218e23231b4e8a4d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_218e23231b4e8a4d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_218e23231b4e8a4d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_218e23231b4e8a4d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_218e23231b4e8a4d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_218e23231b4e8a4d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_218e23231b4e8a4d)]
    fn reference_218e23231b4e8a4d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_218e23231b4e8a4d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ca6efb08c675bfd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6CA6EFB08C675BFD,
        GROUP_NAME,
        "count_rust_r_n_t_r_6ca6efb08c675bfd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6ca6efb08c675bfd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ca6efb08c675bfd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ca6efb08c675bfd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ca6efb08c675bfd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ca6efb08c675bfd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ca6efb08c675bfd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ca6efb08c675bfd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ca6efb08c675bfd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ca6efb08c675bfd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ca6efb08c675bfd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ca6efb08c675bfd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ca6efb08c675bfd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ca6efb08c675bfd)]
    fn rust_6ca6efb08c675bfd(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ca6efb08c675bfd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ca6efb08c675bfd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6CA6EFB08C675BFD,
        GROUP_NAME,
        "count_rust_r_n_t_r_6ca6efb08c675bfd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ca6efb08c675bfd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ca6efb08c675bfd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ca6efb08c675bfd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ca6efb08c675bfd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ca6efb08c675bfd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ca6efb08c675bfd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ca6efb08c675bfd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ca6efb08c675bfd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ca6efb08c675bfd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ca6efb08c675bfd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ca6efb08c675bfd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ca6efb08c675bfd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ca6efb08c675bfd)]
    fn reference_6ca6efb08c675bfd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ca6efb08c675bfd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_728d97eadb999a1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_728D97EADB999A1A,
        GROUP_NAME,
        "count_rust_setup_py_reap_dbs_728d97eadb999a1a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_728d97eadb999a1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_728d97eadb999a1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_728d97eadb999a1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_728d97eadb999a1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_728d97eadb999a1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_728d97eadb999a1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_728d97eadb999a1a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_728d97eadb999a1a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_728d97eadb999a1a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_728d97eadb999a1a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_728d97eadb999a1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_728d97eadb999a1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_728d97eadb999a1a)]
    fn rust_728d97eadb999a1a(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_728d97eadb999a1a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_728d97eadb999a1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_728D97EADB999A1A,
        GROUP_NAME,
        "count_rust_setup_py_reap_dbs_728d97eadb999a1a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_728d97eadb999a1a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_728d97eadb999a1a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_728d97eadb999a1a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_728d97eadb999a1a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_728d97eadb999a1a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_728d97eadb999a1a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_728d97eadb999a1a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_728d97eadb999a1a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_728d97eadb999a1a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_728d97eadb999a1a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_728d97eadb999a1a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_728d97eadb999a1a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_728d97eadb999a1a)]
    fn reference_728d97eadb999a1a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_728d97eadb999a1a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e9eb349cf3b8676d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E9EB349CF3B8676D,
        GROUP_NAME,
        "count_python_r_n_s_2_e9eb349cf3b8676d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e9eb349cf3b8676d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e9eb349cf3b8676d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e9eb349cf3b8676d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e9eb349cf3b8676d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e9eb349cf3b8676d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e9eb349cf3b8676d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e9eb349cf3b8676d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e9eb349cf3b8676d)]
    #[bench::space_run(args = (8usize), setup = setup_native_e9eb349cf3b8676d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e9eb349cf3b8676d)]
    #[bench::alternating(args = (10usize), setup = setup_native_e9eb349cf3b8676d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e9eb349cf3b8676d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e9eb349cf3b8676d)]
    fn native_e9eb349cf3b8676d(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e9eb349cf3b8676d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9eb349cf3b8676d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9EB349CF3B8676D,
        GROUP_NAME,
        "count_rust_r_n_s_2_e9eb349cf3b8676d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9eb349cf3b8676d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9eb349cf3b8676d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9eb349cf3b8676d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9eb349cf3b8676d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9eb349cf3b8676d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9eb349cf3b8676d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9eb349cf3b8676d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9eb349cf3b8676d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9eb349cf3b8676d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9eb349cf3b8676d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9eb349cf3b8676d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9eb349cf3b8676d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9eb349cf3b8676d)]
    fn rust_e9eb349cf3b8676d(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9eb349cf3b8676d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9eb349cf3b8676d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9EB349CF3B8676D,
        GROUP_NAME,
        "count_rust_r_n_s_2_e9eb349cf3b8676d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9eb349cf3b8676d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9eb349cf3b8676d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9eb349cf3b8676d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9eb349cf3b8676d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9eb349cf3b8676d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9eb349cf3b8676d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9eb349cf3b8676d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9eb349cf3b8676d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9eb349cf3b8676d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9eb349cf3b8676d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9eb349cf3b8676d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9eb349cf3b8676d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9eb349cf3b8676d)]
    fn reference_e9eb349cf3b8676d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9eb349cf3b8676d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_46a7457db0a30226(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_46A7457DB0A30226,
        GROUP_NAME,
        "count_rust_r_n_n_r_46a7457db0a30226"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_46a7457db0a30226)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46a7457db0a30226)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46a7457db0a30226)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46a7457db0a30226)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46a7457db0a30226)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46a7457db0a30226)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46a7457db0a30226)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46a7457db0a30226)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46a7457db0a30226)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46a7457db0a30226)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46a7457db0a30226)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46a7457db0a30226)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46a7457db0a30226)]
    fn rust_46a7457db0a30226(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46a7457db0a30226"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46a7457db0a30226(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46A7457DB0A30226,
        GROUP_NAME,
        "count_rust_r_n_n_r_46a7457db0a30226"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46a7457db0a30226)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46a7457db0a30226)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46a7457db0a30226)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46a7457db0a30226)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46a7457db0a30226)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46a7457db0a30226)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46a7457db0a30226)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46a7457db0a30226)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46a7457db0a30226)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46a7457db0a30226)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46a7457db0a30226)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46a7457db0a30226)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46a7457db0a30226)]
    fn reference_46a7457db0a30226(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46a7457db0a30226"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dcbd0dc480e12c99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DCBD0DC480E12C99,
        GROUP_NAME,
        "count_python_user_denied_action_user_dcbd0dc480e12c99"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dcbd0dc480e12c99)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dcbd0dc480e12c99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dcbd0dc480e12c99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dcbd0dc480e12c99)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dcbd0dc480e12c99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dcbd0dc480e12c99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dcbd0dc480e12c99)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dcbd0dc480e12c99)]
    #[bench::space_run(args = (8usize), setup = setup_native_dcbd0dc480e12c99)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dcbd0dc480e12c99)]
    #[bench::alternating(args = (10usize), setup = setup_native_dcbd0dc480e12c99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dcbd0dc480e12c99)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dcbd0dc480e12c99)]
    fn native_dcbd0dc480e12c99(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dcbd0dc480e12c99"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dcbd0dc480e12c99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DCBD0DC480E12C99,
        GROUP_NAME,
        "count_rust_user_denied_action_user_dcbd0dc480e12c99"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dcbd0dc480e12c99)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dcbd0dc480e12c99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dcbd0dc480e12c99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dcbd0dc480e12c99)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dcbd0dc480e12c99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dcbd0dc480e12c99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dcbd0dc480e12c99)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dcbd0dc480e12c99)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dcbd0dc480e12c99)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dcbd0dc480e12c99)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dcbd0dc480e12c99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dcbd0dc480e12c99)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dcbd0dc480e12c99)]
    fn rust_dcbd0dc480e12c99(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dcbd0dc480e12c99"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dcbd0dc480e12c99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DCBD0DC480E12C99,
        GROUP_NAME,
        "count_rust_user_denied_action_user_dcbd0dc480e12c99"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dcbd0dc480e12c99)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dcbd0dc480e12c99)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dcbd0dc480e12c99)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dcbd0dc480e12c99)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dcbd0dc480e12c99)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dcbd0dc480e12c99)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dcbd0dc480e12c99)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dcbd0dc480e12c99)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dcbd0dc480e12c99)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dcbd0dc480e12c99)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dcbd0dc480e12c99)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dcbd0dc480e12c99)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dcbd0dc480e12c99)]
    fn reference_dcbd0dc480e12c99(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dcbd0dc480e12c99"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20e73bcada79ab07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_20E73BCADA79AB07,
        GROUP_NAME,
        "count_rust_portfolio_defi_rebalance_yie_20e73bcada79ab07"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_20e73bcada79ab07)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20e73bcada79ab07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20e73bcada79ab07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20e73bcada79ab07)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20e73bcada79ab07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20e73bcada79ab07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20e73bcada79ab07)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20e73bcada79ab07)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20e73bcada79ab07)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20e73bcada79ab07)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20e73bcada79ab07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20e73bcada79ab07)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20e73bcada79ab07)]
    fn rust_20e73bcada79ab07(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20e73bcada79ab07"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20e73bcada79ab07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20E73BCADA79AB07,
        GROUP_NAME,
        "count_rust_portfolio_defi_rebalance_yie_20e73bcada79ab07"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20e73bcada79ab07)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20e73bcada79ab07)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20e73bcada79ab07)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20e73bcada79ab07)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20e73bcada79ab07)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20e73bcada79ab07)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20e73bcada79ab07)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20e73bcada79ab07)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20e73bcada79ab07)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20e73bcada79ab07)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20e73bcada79ab07)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20e73bcada79ab07)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20e73bcada79ab07)]
    fn reference_20e73bcada79ab07(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20e73bcada79ab07"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af867ea6bc2940be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF867EA6BC2940BE,
        GROUP_NAME,
        "count_python_startoftext_endoftext_s_t_af867ea6bc2940be"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af867ea6bc2940be)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af867ea6bc2940be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af867ea6bc2940be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af867ea6bc2940be)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af867ea6bc2940be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af867ea6bc2940be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af867ea6bc2940be)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af867ea6bc2940be)]
    #[bench::space_run(args = (8usize), setup = setup_native_af867ea6bc2940be)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af867ea6bc2940be)]
    #[bench::alternating(args = (10usize), setup = setup_native_af867ea6bc2940be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af867ea6bc2940be)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af867ea6bc2940be)]
    fn native_af867ea6bc2940be(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af867ea6bc2940be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af867ea6bc2940be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF867EA6BC2940BE,
        GROUP_NAME,
        "count_rust_startoftext_endoftext_s_t_af867ea6bc2940be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af867ea6bc2940be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af867ea6bc2940be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af867ea6bc2940be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af867ea6bc2940be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af867ea6bc2940be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af867ea6bc2940be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af867ea6bc2940be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af867ea6bc2940be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af867ea6bc2940be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af867ea6bc2940be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af867ea6bc2940be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af867ea6bc2940be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af867ea6bc2940be)]
    fn rust_af867ea6bc2940be(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af867ea6bc2940be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af867ea6bc2940be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF867EA6BC2940BE,
        GROUP_NAME,
        "count_rust_startoftext_endoftext_s_t_af867ea6bc2940be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af867ea6bc2940be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af867ea6bc2940be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af867ea6bc2940be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af867ea6bc2940be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af867ea6bc2940be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af867ea6bc2940be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af867ea6bc2940be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af867ea6bc2940be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af867ea6bc2940be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af867ea6bc2940be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af867ea6bc2940be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af867ea6bc2940be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af867ea6bc2940be)]
    fn reference_af867ea6bc2940be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af867ea6bc2940be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_845052b28c467fc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_845052B28C467FC0,
        GROUP_NAME,
        "count_rust_e2_b8_bb_845052b28c467fc0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_845052b28c467fc0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_845052b28c467fc0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_845052b28c467fc0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_845052b28c467fc0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_845052b28c467fc0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_845052b28c467fc0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_845052b28c467fc0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_845052b28c467fc0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_845052b28c467fc0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_845052b28c467fc0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_845052b28c467fc0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_845052b28c467fc0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_845052b28c467fc0)]
    fn rust_845052b28c467fc0(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_845052b28c467fc0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_845052b28c467fc0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_845052B28C467FC0,
        GROUP_NAME,
        "count_rust_e2_b8_bb_845052b28c467fc0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_845052b28c467fc0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_845052b28c467fc0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_845052b28c467fc0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_845052b28c467fc0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_845052b28c467fc0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_845052b28c467fc0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_845052b28c467fc0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_845052b28c467fc0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_845052b28c467fc0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_845052b28c467fc0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_845052b28c467fc0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_845052b28c467fc0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_845052b28c467fc0)]
    fn reference_845052b28c467fc0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_845052b28c467fc0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf75de83f44799f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BF75DE83F44799F5,
        GROUP_NAME,
        "count_rust_left_6yz_ab5_right_bf75de83f44799f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bf75de83f44799f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf75de83f44799f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf75de83f44799f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf75de83f44799f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf75de83f44799f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf75de83f44799f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf75de83f44799f5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf75de83f44799f5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf75de83f44799f5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf75de83f44799f5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf75de83f44799f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf75de83f44799f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf75de83f44799f5)]
    fn rust_bf75de83f44799f5(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf75de83f44799f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf75de83f44799f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF75DE83F44799F5,
        GROUP_NAME,
        "count_rust_left_6yz_ab5_right_bf75de83f44799f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf75de83f44799f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf75de83f44799f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf75de83f44799f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf75de83f44799f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf75de83f44799f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf75de83f44799f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf75de83f44799f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf75de83f44799f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf75de83f44799f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf75de83f44799f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf75de83f44799f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf75de83f44799f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf75de83f44799f5)]
    fn reference_bf75de83f44799f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf75de83f44799f5"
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
                criterion::BenchmarkId::new(RUST_445638967B32FFC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_445638967b32ffc9(regime);
                    bencher.iter(|| rust_445638967b32ffc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_445638967B32FFC9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_445638967b32ffc9(regime);
                    bencher.iter(|| reference_445638967b32ffc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_218E23231B4E8A4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_218e23231b4e8a4d(regime);
                    bencher.iter(|| rust_218e23231b4e8a4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_218E23231B4E8A4D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_218e23231b4e8a4d(regime);
                    bencher.iter(|| reference_218e23231b4e8a4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6CA6EFB08C675BFD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ca6efb08c675bfd(regime);
                    bencher.iter(|| rust_6ca6efb08c675bfd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6CA6EFB08C675BFD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ca6efb08c675bfd(regime);
                    bencher.iter(|| reference_6ca6efb08c675bfd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_728D97EADB999A1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_728d97eadb999a1a(regime);
                    bencher.iter(|| rust_728d97eadb999a1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_728D97EADB999A1A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_728d97eadb999a1a(regime);
                    bencher.iter(|| reference_728d97eadb999a1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E9EB349CF3B8676D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e9eb349cf3b8676d(regime);
                    bencher.iter(|| native_e9eb349cf3b8676d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9EB349CF3B8676D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9eb349cf3b8676d(regime);
                    bencher.iter(|| rust_e9eb349cf3b8676d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9EB349CF3B8676D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9eb349cf3b8676d(regime);
                    bencher.iter(|| reference_e9eb349cf3b8676d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_46A7457DB0A30226.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46a7457db0a30226(regime);
                    bencher.iter(|| rust_46a7457db0a30226(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46A7457DB0A30226.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46a7457db0a30226(regime);
                    bencher.iter(|| reference_46a7457db0a30226(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DCBD0DC480E12C99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dcbd0dc480e12c99(regime);
                    bencher.iter(|| native_dcbd0dc480e12c99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DCBD0DC480E12C99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dcbd0dc480e12c99(regime);
                    bencher.iter(|| rust_dcbd0dc480e12c99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DCBD0DC480E12C99.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dcbd0dc480e12c99(regime);
                    bencher.iter(|| reference_dcbd0dc480e12c99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20E73BCADA79AB07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20e73bcada79ab07(regime);
                    bencher.iter(|| rust_20e73bcada79ab07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20E73BCADA79AB07.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20e73bcada79ab07(regime);
                    bencher.iter(|| reference_20e73bcada79ab07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF867EA6BC2940BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af867ea6bc2940be(regime);
                    bencher.iter(|| native_af867ea6bc2940be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF867EA6BC2940BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af867ea6bc2940be(regime);
                    bencher.iter(|| rust_af867ea6bc2940be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF867EA6BC2940BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af867ea6bc2940be(regime);
                    bencher.iter(|| reference_af867ea6bc2940be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_845052B28C467FC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_845052b28c467fc0(regime);
                    bencher.iter(|| rust_845052b28c467fc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_845052B28C467FC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_845052b28c467fc0(regime);
                    bencher.iter(|| reference_845052b28c467fc0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF75DE83F44799F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf75de83f44799f5(regime);
                    bencher.iter(|| rust_bf75de83f44799f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF75DE83F44799F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf75de83f44799f5(regime);
                    bencher.iter(|| reference_bf75de83f44799f5(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_445638967B32FFC9 , REFERENCE_445638967B32FFC9 , RUST_218E23231B4E8A4D , REFERENCE_218E23231B4E8A4D , RUST_6CA6EFB08C675BFD , REFERENCE_6CA6EFB08C675BFD , RUST_728D97EADB999A1A , REFERENCE_728D97EADB999A1A , NATIVE_E9EB349CF3B8676D , RUST_E9EB349CF3B8676D , REFERENCE_E9EB349CF3B8676D , RUST_46A7457DB0A30226 , REFERENCE_46A7457DB0A30226 , NATIVE_DCBD0DC480E12C99 , RUST_DCBD0DC480E12C99 , REFERENCE_DCBD0DC480E12C99 , RUST_20E73BCADA79AB07 , REFERENCE_20E73BCADA79AB07 , NATIVE_AF867EA6BC2940BE , RUST_AF867EA6BC2940BE , REFERENCE_AF867EA6BC2940BE , RUST_845052B28C467FC0 , REFERENCE_845052B28C467FC0 , RUST_BF75DE83F44799F5 , REFERENCE_BF75DE83F44799F5] , } , } ,);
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
