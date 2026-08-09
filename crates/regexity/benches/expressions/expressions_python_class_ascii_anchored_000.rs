//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_class_ascii_anchored_000";
regexity::regex!(Native0, "^[~a-zA-Z_]", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^[~a-zA-Z_]", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^[+-]\\[", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^[+-]\\[", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^[a-zA-Z]:[\\\\/]", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^[a-zA-Z]:[\\\\/]", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^-[a-zA-Z]", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^-[a-zA-Z]", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^-[a-zA-Z]$", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^-[a-zA-Z]$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^-[a-zA-Z]=", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^-[a-zA-Z]=", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "[fFlL]\\b", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "[fFlL]\\b", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "-[a-z]\\b", dialect = Python);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "-[a-z]\\b", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
static ENTRIES: [support::Entry; 8usize] = [
    support::Entry {
        local: 0usize,
        index: 11690usize,
        id: "21bb20d26892e840",
        pattern: "^[~a-zA-Z_]",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/autosummary/__init__.py#L216",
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
        index: 15428usize,
        id: "14a5e4fcb6d6ddc4",
        pattern: "^[+-]\\[",
        engine: "Python re",
        url: "https://github.com/JWIMaster/Swift-5.10.1-for-iOS-6/blob/1f2dccbc1251c6e4d65c054d77b99666a5194de7/utils/cmpcodesize/cmpcodesize/compare.py#L22",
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
        index: 11557usize,
        id: "1c07da15b5551e62",
        pattern: "^[a-zA-Z]:[\\\\/]",
        engine: "Python re",
        url: "https://github.com/ipython/ipython/blob/a487a06bb1193f4d166210153e7068af694ec2ae/IPython/core/completer.py#L2697",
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
        index: 10358usize,
        id: "c7d3b3554c836f24",
        pattern: "^-[a-zA-Z]",
        engine: "Python re",
        url: "https://github.com/google/python-fire/blob/716bbc23d7eca949fdb682172283c8d18f742cb6/fire/core.py#L962",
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
        index: 10359usize,
        id: "1028b9f103559d00",
        pattern: "^-[a-zA-Z]$",
        engine: "Python re",
        url: "https://github.com/google/python-fire/blob/716bbc23d7eca949fdb682172283c8d18f742cb6/fire/core.py#L957",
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
        index: 10361usize,
        id: "1028d2f10355c77b",
        pattern: "^-[a-zA-Z]=",
        engine: "Python re",
        url: "https://github.com/google/python-fire/blob/716bbc23d7eca949fdb682172283c8d18f742cb6/fire/core.py#L957",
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
        index: 6213usize,
        id: "3931b61f1cc72e3f",
        pattern: "[fFlL]\\b",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/util/cfamily.py#L72",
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
        index: 3371usize,
        id: "bc511e0cfd2aeca4",
        pattern: "-[a-z]\\b",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/idlelib/editor.py#L1687",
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
];
mod measurements {
    use super::*;
    fn setup_rust_21bb20d26892e840(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_21BB20D26892E840,
        GROUP_NAME,
        "count_rust_a_za_z_21bb20d26892e840"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_21bb20d26892e840)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_21bb20d26892e840)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_21bb20d26892e840)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_21bb20d26892e840)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_21bb20d26892e840)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_21bb20d26892e840)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_21bb20d26892e840)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_21bb20d26892e840)]
    #[bench::space_run(args = (8usize), setup = setup_rust_21bb20d26892e840)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_21bb20d26892e840)]
    #[bench::alternating(args = (10usize), setup = setup_rust_21bb20d26892e840)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_21bb20d26892e840)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_21bb20d26892e840)]
    fn rust_21bb20d26892e840(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_21bb20d26892e840"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_21bb20d26892e840(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_21BB20D26892E840,
        GROUP_NAME,
        "count_rust_a_za_z_21bb20d26892e840"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_21bb20d26892e840)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_21bb20d26892e840)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_21bb20d26892e840)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_21bb20d26892e840)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_21bb20d26892e840)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_21bb20d26892e840)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_21bb20d26892e840)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_21bb20d26892e840)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_21bb20d26892e840)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_21bb20d26892e840)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_21bb20d26892e840)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_21bb20d26892e840)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_21bb20d26892e840)]
    fn reference_21bb20d26892e840(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_21bb20d26892e840"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_14a5e4fcb6d6ddc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_14A5E4FCB6D6DDC4,
        GROUP_NAME,
        "count_rust_pattern_14a5e4fcb6d6ddc4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_14a5e4fcb6d6ddc4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_14a5e4fcb6d6ddc4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_14a5e4fcb6d6ddc4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_14a5e4fcb6d6ddc4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_14a5e4fcb6d6ddc4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_14a5e4fcb6d6ddc4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_14a5e4fcb6d6ddc4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_14a5e4fcb6d6ddc4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_14a5e4fcb6d6ddc4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_14a5e4fcb6d6ddc4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_14a5e4fcb6d6ddc4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_14a5e4fcb6d6ddc4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_14a5e4fcb6d6ddc4)]
    fn rust_14a5e4fcb6d6ddc4(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_14a5e4fcb6d6ddc4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_14a5e4fcb6d6ddc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_14A5E4FCB6D6DDC4,
        GROUP_NAME,
        "count_rust_pattern_14a5e4fcb6d6ddc4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_14a5e4fcb6d6ddc4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_14a5e4fcb6d6ddc4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_14a5e4fcb6d6ddc4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_14a5e4fcb6d6ddc4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_14a5e4fcb6d6ddc4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_14a5e4fcb6d6ddc4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_14a5e4fcb6d6ddc4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_14a5e4fcb6d6ddc4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_14a5e4fcb6d6ddc4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_14a5e4fcb6d6ddc4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_14a5e4fcb6d6ddc4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_14a5e4fcb6d6ddc4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_14a5e4fcb6d6ddc4)]
    fn reference_14a5e4fcb6d6ddc4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_14a5e4fcb6d6ddc4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1c07da15b5551e62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1C07DA15B5551E62,
        GROUP_NAME,
        "count_rust_a_za_z_1c07da15b5551e62"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1c07da15b5551e62)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1c07da15b5551e62)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1c07da15b5551e62)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1c07da15b5551e62)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1c07da15b5551e62)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1c07da15b5551e62)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1c07da15b5551e62)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1c07da15b5551e62)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1c07da15b5551e62)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1c07da15b5551e62)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1c07da15b5551e62)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1c07da15b5551e62)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1c07da15b5551e62)]
    fn rust_1c07da15b5551e62(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1c07da15b5551e62"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1c07da15b5551e62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1C07DA15B5551E62,
        GROUP_NAME,
        "count_rust_a_za_z_1c07da15b5551e62"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1c07da15b5551e62)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1c07da15b5551e62)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1c07da15b5551e62)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1c07da15b5551e62)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1c07da15b5551e62)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1c07da15b5551e62)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1c07da15b5551e62)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1c07da15b5551e62)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1c07da15b5551e62)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1c07da15b5551e62)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1c07da15b5551e62)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1c07da15b5551e62)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1c07da15b5551e62)]
    fn reference_1c07da15b5551e62(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1c07da15b5551e62"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c7d3b3554c836f24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C7D3B3554C836F24,
        GROUP_NAME,
        "count_rust_a_za_z_c7d3b3554c836f24"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c7d3b3554c836f24)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c7d3b3554c836f24)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c7d3b3554c836f24)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c7d3b3554c836f24)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c7d3b3554c836f24)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c7d3b3554c836f24)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c7d3b3554c836f24)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c7d3b3554c836f24)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c7d3b3554c836f24)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c7d3b3554c836f24)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c7d3b3554c836f24)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c7d3b3554c836f24)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c7d3b3554c836f24)]
    fn rust_c7d3b3554c836f24(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c7d3b3554c836f24"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c7d3b3554c836f24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C7D3B3554C836F24,
        GROUP_NAME,
        "count_rust_a_za_z_c7d3b3554c836f24"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c7d3b3554c836f24)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c7d3b3554c836f24)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c7d3b3554c836f24)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c7d3b3554c836f24)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c7d3b3554c836f24)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c7d3b3554c836f24)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c7d3b3554c836f24)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c7d3b3554c836f24)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c7d3b3554c836f24)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c7d3b3554c836f24)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c7d3b3554c836f24)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c7d3b3554c836f24)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c7d3b3554c836f24)]
    fn reference_c7d3b3554c836f24(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c7d3b3554c836f24"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1028b9f103559d00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1028B9F103559D00,
        GROUP_NAME,
        "count_python_a_za_z_1028b9f103559d00"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1028b9f103559d00)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1028b9f103559d00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1028b9f103559d00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1028b9f103559d00)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1028b9f103559d00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1028b9f103559d00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1028b9f103559d00)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1028b9f103559d00)]
    #[bench::space_run(args = (8usize), setup = setup_native_1028b9f103559d00)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1028b9f103559d00)]
    #[bench::alternating(args = (10usize), setup = setup_native_1028b9f103559d00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1028b9f103559d00)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1028b9f103559d00)]
    fn native_1028b9f103559d00(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1028b9f103559d00"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1028b9f103559d00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1028B9F103559D00,
        GROUP_NAME,
        "count_rust_a_za_z_1028b9f103559d00"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1028b9f103559d00)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1028b9f103559d00)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1028b9f103559d00)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1028b9f103559d00)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1028b9f103559d00)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1028b9f103559d00)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1028b9f103559d00)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1028b9f103559d00)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1028b9f103559d00)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1028b9f103559d00)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1028b9f103559d00)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1028b9f103559d00)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1028b9f103559d00)]
    fn rust_1028b9f103559d00(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1028b9f103559d00"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1028b9f103559d00(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1028B9F103559D00,
        GROUP_NAME,
        "count_rust_a_za_z_1028b9f103559d00"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1028b9f103559d00)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1028b9f103559d00)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1028b9f103559d00)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1028b9f103559d00)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1028b9f103559d00)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1028b9f103559d00)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1028b9f103559d00)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1028b9f103559d00)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1028b9f103559d00)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1028b9f103559d00)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1028b9f103559d00)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1028b9f103559d00)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1028b9f103559d00)]
    fn reference_1028b9f103559d00(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1028b9f103559d00"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1028d2f10355c77b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1028D2F10355C77B,
        GROUP_NAME,
        "count_rust_a_za_z_1028d2f10355c77b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1028d2f10355c77b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1028d2f10355c77b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1028d2f10355c77b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1028d2f10355c77b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1028d2f10355c77b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1028d2f10355c77b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1028d2f10355c77b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1028d2f10355c77b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1028d2f10355c77b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1028d2f10355c77b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1028d2f10355c77b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1028d2f10355c77b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1028d2f10355c77b)]
    fn rust_1028d2f10355c77b(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1028d2f10355c77b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1028d2f10355c77b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1028D2F10355C77B,
        GROUP_NAME,
        "count_rust_a_za_z_1028d2f10355c77b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1028d2f10355c77b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1028d2f10355c77b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1028d2f10355c77b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1028d2f10355c77b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1028d2f10355c77b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1028d2f10355c77b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1028d2f10355c77b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1028d2f10355c77b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1028d2f10355c77b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1028d2f10355c77b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1028d2f10355c77b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1028d2f10355c77b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1028d2f10355c77b)]
    fn reference_1028d2f10355c77b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1028d2f10355c77b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3931b61f1cc72e3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3931B61F1CC72E3F,
        GROUP_NAME,
        "count_python_ffll_b_3931b61f1cc72e3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3931b61f1cc72e3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3931b61f1cc72e3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3931b61f1cc72e3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3931b61f1cc72e3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3931b61f1cc72e3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3931b61f1cc72e3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3931b61f1cc72e3f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3931b61f1cc72e3f)]
    #[bench::space_run(args = (8usize), setup = setup_native_3931b61f1cc72e3f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3931b61f1cc72e3f)]
    #[bench::alternating(args = (10usize), setup = setup_native_3931b61f1cc72e3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3931b61f1cc72e3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3931b61f1cc72e3f)]
    fn native_3931b61f1cc72e3f(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3931b61f1cc72e3f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3931b61f1cc72e3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3931B61F1CC72E3F,
        GROUP_NAME,
        "count_rust_ffll_b_3931b61f1cc72e3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3931b61f1cc72e3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3931b61f1cc72e3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3931b61f1cc72e3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3931b61f1cc72e3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3931b61f1cc72e3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3931b61f1cc72e3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3931b61f1cc72e3f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3931b61f1cc72e3f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3931b61f1cc72e3f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3931b61f1cc72e3f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3931b61f1cc72e3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3931b61f1cc72e3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3931b61f1cc72e3f)]
    fn rust_3931b61f1cc72e3f(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3931b61f1cc72e3f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3931b61f1cc72e3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3931B61F1CC72E3F,
        GROUP_NAME,
        "count_rust_ffll_b_3931b61f1cc72e3f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3931b61f1cc72e3f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3931b61f1cc72e3f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3931b61f1cc72e3f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3931b61f1cc72e3f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3931b61f1cc72e3f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3931b61f1cc72e3f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3931b61f1cc72e3f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3931b61f1cc72e3f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3931b61f1cc72e3f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3931b61f1cc72e3f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3931b61f1cc72e3f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3931b61f1cc72e3f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3931b61f1cc72e3f)]
    fn reference_3931b61f1cc72e3f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3931b61f1cc72e3f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bc511e0cfd2aeca4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BC511E0CFD2AECA4,
        GROUP_NAME,
        "count_python_a_z_b_bc511e0cfd2aeca4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bc511e0cfd2aeca4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bc511e0cfd2aeca4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bc511e0cfd2aeca4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bc511e0cfd2aeca4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bc511e0cfd2aeca4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bc511e0cfd2aeca4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bc511e0cfd2aeca4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bc511e0cfd2aeca4)]
    #[bench::space_run(args = (8usize), setup = setup_native_bc511e0cfd2aeca4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bc511e0cfd2aeca4)]
    #[bench::alternating(args = (10usize), setup = setup_native_bc511e0cfd2aeca4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bc511e0cfd2aeca4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bc511e0cfd2aeca4)]
    fn native_bc511e0cfd2aeca4(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bc511e0cfd2aeca4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc511e0cfd2aeca4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BC511E0CFD2AECA4, GROUP_NAME, "count_rust_a_z_b_bc511e0cfd2aeca4")]
    #[bench::empty(args = (0usize), setup = setup_rust_bc511e0cfd2aeca4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc511e0cfd2aeca4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc511e0cfd2aeca4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc511e0cfd2aeca4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc511e0cfd2aeca4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc511e0cfd2aeca4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc511e0cfd2aeca4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc511e0cfd2aeca4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc511e0cfd2aeca4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc511e0cfd2aeca4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc511e0cfd2aeca4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc511e0cfd2aeca4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc511e0cfd2aeca4)]
    fn rust_bc511e0cfd2aeca4(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc511e0cfd2aeca4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc511e0cfd2aeca4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC511E0CFD2AECA4,
        GROUP_NAME,
        "count_rust_a_z_b_bc511e0cfd2aeca4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc511e0cfd2aeca4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc511e0cfd2aeca4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc511e0cfd2aeca4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc511e0cfd2aeca4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc511e0cfd2aeca4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc511e0cfd2aeca4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc511e0cfd2aeca4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc511e0cfd2aeca4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc511e0cfd2aeca4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc511e0cfd2aeca4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc511e0cfd2aeca4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc511e0cfd2aeca4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc511e0cfd2aeca4)]
    fn reference_bc511e0cfd2aeca4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc511e0cfd2aeca4"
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
                criterion::BenchmarkId::new(RUST_21BB20D26892E840.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_21bb20d26892e840(regime);
                    bencher.iter(|| rust_21bb20d26892e840(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_21BB20D26892E840.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_21bb20d26892e840(regime);
                    bencher.iter(|| reference_21bb20d26892e840(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_14A5E4FCB6D6DDC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_14a5e4fcb6d6ddc4(regime);
                    bencher.iter(|| rust_14a5e4fcb6d6ddc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_14A5E4FCB6D6DDC4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_14a5e4fcb6d6ddc4(regime);
                    bencher.iter(|| reference_14a5e4fcb6d6ddc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1C07DA15B5551E62.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1c07da15b5551e62(regime);
                    bencher.iter(|| rust_1c07da15b5551e62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1C07DA15B5551E62.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1c07da15b5551e62(regime);
                    bencher.iter(|| reference_1c07da15b5551e62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C7D3B3554C836F24.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c7d3b3554c836f24(regime);
                    bencher.iter(|| rust_c7d3b3554c836f24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C7D3B3554C836F24.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c7d3b3554c836f24(regime);
                    bencher.iter(|| reference_c7d3b3554c836f24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1028B9F103559D00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1028b9f103559d00(regime);
                    bencher.iter(|| native_1028b9f103559d00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1028B9F103559D00.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1028b9f103559d00(regime);
                    bencher.iter(|| rust_1028b9f103559d00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1028B9F103559D00.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1028b9f103559d00(regime);
                    bencher.iter(|| reference_1028b9f103559d00(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1028D2F10355C77B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1028d2f10355c77b(regime);
                    bencher.iter(|| rust_1028d2f10355c77b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1028D2F10355C77B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1028d2f10355c77b(regime);
                    bencher.iter(|| reference_1028d2f10355c77b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3931B61F1CC72E3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3931b61f1cc72e3f(regime);
                    bencher.iter(|| native_3931b61f1cc72e3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3931B61F1CC72E3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3931b61f1cc72e3f(regime);
                    bencher.iter(|| rust_3931b61f1cc72e3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3931B61F1CC72E3F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3931b61f1cc72e3f(regime);
                    bencher.iter(|| reference_3931b61f1cc72e3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BC511E0CFD2AECA4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bc511e0cfd2aeca4(regime);
                    bencher.iter(|| native_bc511e0cfd2aeca4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC511E0CFD2AECA4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc511e0cfd2aeca4(regime);
                    bencher.iter(|| rust_bc511e0cfd2aeca4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC511E0CFD2AECA4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc511e0cfd2aeca4(regime);
                    bencher.iter(|| reference_bc511e0cfd2aeca4(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_21BB20D26892E840 , REFERENCE_21BB20D26892E840 , RUST_14A5E4FCB6D6DDC4 , REFERENCE_14A5E4FCB6D6DDC4 , RUST_1C07DA15B5551E62 , REFERENCE_1C07DA15B5551E62 , RUST_C7D3B3554C836F24 , REFERENCE_C7D3B3554C836F24 , NATIVE_1028B9F103559D00 , RUST_1028B9F103559D00 , REFERENCE_1028B9F103559D00 , RUST_1028D2F10355C77B , REFERENCE_1028D2F10355C77B , NATIVE_3931B61F1CC72E3F , RUST_3931B61F1CC72E3F , REFERENCE_3931B61F1CC72E3F , NATIVE_BC511E0CFD2AECA4 , RUST_BC511E0CFD2AECA4 , REFERENCE_BC511E0CFD2AECA4] , } , } ,);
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
