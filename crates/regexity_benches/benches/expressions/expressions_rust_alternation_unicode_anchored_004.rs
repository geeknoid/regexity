//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_alternation_unicode_anchored_004";
regexity::regex!(Native0, "(?i)(?:\\b|_)(?:msvc)(?:\\b|_)", dialect = Rust);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "(?i)(?:\\b|_)(?:mingw-w64|win(?:32|64|dows)?)(?:\\b|_)",
    dialect = Rust
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "(?i)(?:\\s|^)(\\d{1,2}|[ivx]+)\\s*$",
    dialect = Rust
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "(^[.-]|[^a-zA-Z0-9_-])+", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "(^\\.{0,2}\\/)|(^[A-Za-z]+:\\S)", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "(`.*?`)|(`[^`]*$)", dialect = Rust);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "(\\d{2})T(\\d{2})|(\\d{2})Z\\b", dialect = Rust);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "^[0-9]|[^a-zA-Z0-9$_]", dialect = Rust);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "\\A\\s|\\s\\B|(\\s)\\b", dialect = Rust);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "^\\[(\\\\*[\\w:]+\\\\*)\\](\\.)|(\\.)\\[(\\\\*[\\w:]+\\\\*)\\](\\.|\\z)|\\[(\\\\*[\\w:]+\\\\*)\\]",
    dialect = Rust
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "(?im)^.*(?:usage|options):|---+", dialect = Rust);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "(?i)\\bPR ?#?\\d+|#\\d{4,}", dialect = Rust);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "(?x)\n        \\b[a-zA-Z]\\s{2,}[a-zA-Z]\\s{2,}[a-zA-Z]\\b |  # Scattered chars\n        [.]{3,}|[_]{3,} |                              # Repeated punctuation\n        \\s[.,;:!?]\\s |                                 # Isolated punctuation\n        \\b[a-zA-Z]+[0-9]+[a-zA-Z]+[a-zA-Z0-9]*\\b |   # Malformed words\n        \\s{3,}                                        # Excessive whitespace\n    ",
    dialect = Rust
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "(?:\\(!(\\d+)\\)$|See merge request [^\\s]+!(\\d+))",
    dialect = Rust
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "\\s|'|(^|/)-", dialect = Rust);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
static ENTRIES: [support::Entry; 15usize] = [
    support::Entry {
        local: 0usize,
        index: 1438usize,
        id: "6053740df1dea16f",
        pattern: "(?i)(?:\\b|_)(?:msvc)(?:\\b|_)",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/backend/asset_matcher.rs#L180",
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
        index: 1437usize,
        id: "4e76f6e554ae5777",
        pattern: "(?i)(?:\\b|_)(?:mingw-w64|win(?:32|64|dows)?)(?:\\b|_)",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/backend/asset_matcher.rs#L135",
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
        index: 14499usize,
        id: "0cfb9c7b035d1b08",
        pattern: "(?i)(?:\\s|^)(\\d{1,2}|[ivx]+)\\s*$",
        engine: "Rust regex",
        url: "https://github.com/harborstremio/harbor/blob/0117755855d3f43960bad3f9f62b69ef851d5991/harbor-core/src/trust.rs#L98",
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
        index: 2897usize,
        id: "37bc5306309d1014",
        pattern: "(^[.-]|[^a-zA-Z0-9_-])+",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_core/src/options/output.rs#L302",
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
        index: 2907usize,
        id: "86ddb841f5179e68",
        pattern: "(^\\.{0,2}\\/)|(^[A-Za-z]+:\\S)",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_doc/blob/3f60f02414ba3e4087fd4d36e110c6fa1ee5bf41/src/html/jsdoc.rs#L17",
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
        index: 2989usize,
        id: "98ea4e0eddb54cea",
        pattern: "(`.*?`)|(`[^`]*$)",
        engine: "Rust regex",
        url: "https://github.com/casey/just/blob/b20386abdbae867a49cdff6c3c0f2b547faa9b23/src/subcommand.rs#L10",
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
        index: 14327usize,
        id: "918f23104de5168c",
        pattern: "(\\d{2})T(\\d{2})|(\\d{2})Z\\b",
        engine: "Rust regex",
        url: "https://github.com/pnnbao97/sea-g2p/blob/ee2e80b0ac47f1d9403f5c5fd88ecd6265e4e6b1/src/lang/vi/datestime.rs#L50",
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
    support::Entry {
        local: 7usize,
        index: 11076usize,
        id: "02af84bbe96a8312",
        pattern: "^[0-9]|[^a-zA-Z0-9$_]",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_doc/blob/3f60f02414ba3e4087fd4d36e110c6fa1ee5bf41/src/html/usage.rs#L26",
        dialect: "rust",
        native: Some(native_count_7),
        rust: Some(native_count_7),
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
        index: 14343usize,
        id: "f3c45bd2ef9f920c",
        pattern: "\\A\\s|\\s\\B|(\\s)\\b",
        engine: "Rust regex",
        url: "https://github.com/cjpais/transcribe-rs/blob/efc66111d519a434e28d51d94740008a7ce29360/src/onnx/parakeet/mod.rs#L52",
        dialect: "rust",
        native: Some(native_count_8),
        rust: Some(native_count_8),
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
        index: 11905usize,
        id: "83d9953fbda61c89",
        pattern: "^\\[(\\\\*[\\w:]+\\\\*)\\](\\.)|(\\.)\\[(\\\\*[\\w:]+\\\\*)\\](\\.|\\z)|\\[(\\\\*[\\w:]+\\\\*)\\]",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack/src/builder/mod.rs#L2747",
        dialect: "rust",
        native: Some(native_count_9),
        rust: Some(native_count_9),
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
        index: 1620usize,
        id: "5ad292b4131df302",
        pattern: "(?im)^.*(?:usage|options):|---+",
        engine: "Rust regex",
        url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/util.rs#L61",
        dialect: "rust",
        native: Some(native_count_10),
        rust: Some(native_count_10),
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
        index: 14711usize,
        id: "cbfe7f696546edaf",
        pattern: "(?i)\\bPR ?#?\\d+|#\\d{4,}",
        engine: "Rust regex",
        url: "https://github.com/fluree/db/blob/54ab2f7c1b071f02aafdbeb660318f1859617a97/fluree-db-memory/src/audit.rs#L358",
        dialect: "rust",
        native: Some(native_count_11),
        rust: Some(native_count_11),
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
        index: 14277usize,
        id: "e8073c9f76bf311a",
        pattern: "(?x)\n        \\b[a-zA-Z]\\s{2,}[a-zA-Z]\\s{2,}[a-zA-Z]\\b |  # Scattered chars\n        [.]{3,}|[_]{3,} |                              # Repeated punctuation\n        \\s[.,;:!?]\\s |                                 # Isolated punctuation\n        \\b[a-zA-Z]+[0-9]+[a-zA-Z]+[a-zA-Z0-9]*\\b |   # Malformed words\n        \\s{3,}                                        # Excessive whitespace\n    ",
        engine: "Rust regex",
        url: "https://github.com/xberg-io/xberg/blob/3025e8cbb22bd653443428a4ac352489a7f9b831/crates/xberg/src/text/quality.rs#L31",
        dialect: "rust",
        native: Some(native_count_12),
        rust: Some(native_count_12),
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
        index: 14684usize,
        id: "bfeb26952d07dd2e",
        pattern: "(?:\\(!(\\d+)\\)$|See merge request [^\\s]+!(\\d+))",
        engine: "Rust regex",
        url: "https://github.com/MotionMAIN/zed/blob/9867f16c775dc465137e451ea4a55b39d0e4be1f/crates/git_hosting_providers/src/providers/gitlab.rs#L24",
        dialect: "rust",
        native: Some(native_count_13),
        rust: Some(native_count_13),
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
        index: 8371usize,
        id: "76e942a0dc375532",
        pattern: "\\s|'|(^|/)-",
        engine: "Rust regex",
        url: "https://github.com/facebook/sapling/blob/ec5a6d75a0f6cccccdeeb78195281fcc4b532f93/eden/mononoke/features/hooks/src/implementations/no_questionable_filenames.rs#L55",
        dialect: "rust",
        native: Some(native_count_14),
        rust: Some(native_count_14),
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
    fn setup_native_6053740df1dea16f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6053740DF1DEA16F,
        GROUP_NAME,
        "count_rust_i_b_msvc_b_6053740df1dea16f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6053740df1dea16f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6053740df1dea16f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6053740df1dea16f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6053740df1dea16f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6053740df1dea16f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6053740df1dea16f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6053740df1dea16f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6053740df1dea16f)]
    #[bench::space_run(args = (8usize), setup = setup_native_6053740df1dea16f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6053740df1dea16f)]
    #[bench::alternating(args = (10usize), setup = setup_native_6053740df1dea16f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6053740df1dea16f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6053740df1dea16f)]
    fn native_6053740df1dea16f(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6053740df1dea16f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6053740df1dea16f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6053740DF1DEA16F,
        GROUP_NAME,
        "count_rust_i_b_msvc_b_6053740df1dea16f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6053740df1dea16f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6053740df1dea16f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6053740df1dea16f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6053740df1dea16f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6053740df1dea16f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6053740df1dea16f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6053740df1dea16f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6053740df1dea16f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6053740df1dea16f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6053740df1dea16f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6053740df1dea16f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6053740df1dea16f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6053740df1dea16f)]
    fn reference_6053740df1dea16f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6053740df1dea16f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4e76f6e554ae5777(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4E76F6E554AE5777,
        GROUP_NAME,
        "count_rust_i_b_mingw_w64_4e76f6e554ae5777"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4e76f6e554ae5777)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4e76f6e554ae5777)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4e76f6e554ae5777)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4e76f6e554ae5777)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4e76f6e554ae5777)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4e76f6e554ae5777)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4e76f6e554ae5777)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4e76f6e554ae5777)]
    #[bench::space_run(args = (8usize), setup = setup_native_4e76f6e554ae5777)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4e76f6e554ae5777)]
    #[bench::alternating(args = (10usize), setup = setup_native_4e76f6e554ae5777)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4e76f6e554ae5777)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4e76f6e554ae5777)]
    fn native_4e76f6e554ae5777(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4e76f6e554ae5777"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e76f6e554ae5777(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E76F6E554AE5777,
        GROUP_NAME,
        "count_rust_i_b_mingw_w64_4e76f6e554ae5777"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e76f6e554ae5777)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e76f6e554ae5777)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e76f6e554ae5777)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e76f6e554ae5777)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e76f6e554ae5777)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e76f6e554ae5777)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e76f6e554ae5777)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e76f6e554ae5777)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e76f6e554ae5777)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e76f6e554ae5777)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e76f6e554ae5777)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e76f6e554ae5777)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e76f6e554ae5777)]
    fn reference_4e76f6e554ae5777(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e76f6e554ae5777"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0cfb9c7b035d1b08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0CFB9C7B035D1B08,
        GROUP_NAME,
        "count_rust_i_s_d_1_0cfb9c7b035d1b08"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0cfb9c7b035d1b08)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0cfb9c7b035d1b08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0cfb9c7b035d1b08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0cfb9c7b035d1b08)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0cfb9c7b035d1b08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0cfb9c7b035d1b08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0cfb9c7b035d1b08)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0cfb9c7b035d1b08)]
    #[bench::space_run(args = (8usize), setup = setup_native_0cfb9c7b035d1b08)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0cfb9c7b035d1b08)]
    #[bench::alternating(args = (10usize), setup = setup_native_0cfb9c7b035d1b08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0cfb9c7b035d1b08)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0cfb9c7b035d1b08)]
    fn native_0cfb9c7b035d1b08(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0cfb9c7b035d1b08"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0cfb9c7b035d1b08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0CFB9C7B035D1B08,
        GROUP_NAME,
        "count_rust_i_s_d_1_0cfb9c7b035d1b08"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0cfb9c7b035d1b08)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0cfb9c7b035d1b08)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0cfb9c7b035d1b08)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0cfb9c7b035d1b08)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0cfb9c7b035d1b08)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0cfb9c7b035d1b08)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0cfb9c7b035d1b08)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0cfb9c7b035d1b08)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0cfb9c7b035d1b08)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0cfb9c7b035d1b08)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0cfb9c7b035d1b08)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0cfb9c7b035d1b08)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0cfb9c7b035d1b08)]
    fn reference_0cfb9c7b035d1b08(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0cfb9c7b035d1b08"
        );
        std::hint::black_box(result)
    }
    fn setup_native_37bc5306309d1014(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_37BC5306309D1014,
        GROUP_NAME,
        "count_rust_a_za_z0_9_37bc5306309d1014"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_37bc5306309d1014)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_37bc5306309d1014)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_37bc5306309d1014)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_37bc5306309d1014)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_37bc5306309d1014)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_37bc5306309d1014)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_37bc5306309d1014)]
    #[bench::zero_run(args = (7usize), setup = setup_native_37bc5306309d1014)]
    #[bench::space_run(args = (8usize), setup = setup_native_37bc5306309d1014)]
    #[bench::newline_run(args = (9usize), setup = setup_native_37bc5306309d1014)]
    #[bench::alternating(args = (10usize), setup = setup_native_37bc5306309d1014)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_37bc5306309d1014)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_37bc5306309d1014)]
    fn native_37bc5306309d1014(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_37bc5306309d1014"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37bc5306309d1014(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37BC5306309D1014,
        GROUP_NAME,
        "count_rust_a_za_z0_9_37bc5306309d1014"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37bc5306309d1014)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37bc5306309d1014)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37bc5306309d1014)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37bc5306309d1014)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37bc5306309d1014)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37bc5306309d1014)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37bc5306309d1014)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37bc5306309d1014)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37bc5306309d1014)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37bc5306309d1014)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37bc5306309d1014)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37bc5306309d1014)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37bc5306309d1014)]
    fn reference_37bc5306309d1014(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37bc5306309d1014"
        );
        std::hint::black_box(result)
    }
    fn setup_native_86ddb841f5179e68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_86DDB841F5179E68,
        GROUP_NAME,
        "count_rust_0_2_a_za_86ddb841f5179e68"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_86ddb841f5179e68)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_86ddb841f5179e68)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_86ddb841f5179e68)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_86ddb841f5179e68)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_86ddb841f5179e68)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_86ddb841f5179e68)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_86ddb841f5179e68)]
    #[bench::zero_run(args = (7usize), setup = setup_native_86ddb841f5179e68)]
    #[bench::space_run(args = (8usize), setup = setup_native_86ddb841f5179e68)]
    #[bench::newline_run(args = (9usize), setup = setup_native_86ddb841f5179e68)]
    #[bench::alternating(args = (10usize), setup = setup_native_86ddb841f5179e68)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_86ddb841f5179e68)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_86ddb841f5179e68)]
    fn native_86ddb841f5179e68(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_86ddb841f5179e68"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_86ddb841f5179e68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_86DDB841F5179E68,
        GROUP_NAME,
        "count_rust_0_2_a_za_86ddb841f5179e68"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_86ddb841f5179e68)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_86ddb841f5179e68)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_86ddb841f5179e68)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_86ddb841f5179e68)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_86ddb841f5179e68)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_86ddb841f5179e68)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_86ddb841f5179e68)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_86ddb841f5179e68)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_86ddb841f5179e68)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_86ddb841f5179e68)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_86ddb841f5179e68)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_86ddb841f5179e68)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_86ddb841f5179e68)]
    fn reference_86ddb841f5179e68(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_86ddb841f5179e68"
        );
        std::hint::black_box(result)
    }
    fn setup_native_98ea4e0eddb54cea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_98EA4E0EDDB54CEA,
        GROUP_NAME,
        "count_rust_pattern_98ea4e0eddb54cea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_98ea4e0eddb54cea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_98ea4e0eddb54cea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_98ea4e0eddb54cea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_98ea4e0eddb54cea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_98ea4e0eddb54cea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_98ea4e0eddb54cea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_98ea4e0eddb54cea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_98ea4e0eddb54cea)]
    #[bench::space_run(args = (8usize), setup = setup_native_98ea4e0eddb54cea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_98ea4e0eddb54cea)]
    #[bench::alternating(args = (10usize), setup = setup_native_98ea4e0eddb54cea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_98ea4e0eddb54cea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_98ea4e0eddb54cea)]
    fn native_98ea4e0eddb54cea(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_98ea4e0eddb54cea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98ea4e0eddb54cea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98EA4E0EDDB54CEA,
        GROUP_NAME,
        "count_rust_pattern_98ea4e0eddb54cea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98ea4e0eddb54cea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98ea4e0eddb54cea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98ea4e0eddb54cea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98ea4e0eddb54cea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98ea4e0eddb54cea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98ea4e0eddb54cea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98ea4e0eddb54cea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98ea4e0eddb54cea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98ea4e0eddb54cea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98ea4e0eddb54cea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98ea4e0eddb54cea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98ea4e0eddb54cea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98ea4e0eddb54cea)]
    fn reference_98ea4e0eddb54cea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98ea4e0eddb54cea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_918f23104de5168c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_918F23104DE5168C,
        GROUP_NAME,
        "count_rust_d_2_t_d_918f23104de5168c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_918f23104de5168c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_918f23104de5168c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_918f23104de5168c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_918f23104de5168c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_918f23104de5168c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_918f23104de5168c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_918f23104de5168c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_918f23104de5168c)]
    #[bench::space_run(args = (8usize), setup = setup_native_918f23104de5168c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_918f23104de5168c)]
    #[bench::alternating(args = (10usize), setup = setup_native_918f23104de5168c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_918f23104de5168c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_918f23104de5168c)]
    fn native_918f23104de5168c(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_918f23104de5168c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_918f23104de5168c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_918F23104DE5168C,
        GROUP_NAME,
        "count_rust_d_2_t_d_918f23104de5168c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_918f23104de5168c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_918f23104de5168c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_918f23104de5168c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_918f23104de5168c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_918f23104de5168c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_918f23104de5168c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_918f23104de5168c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_918f23104de5168c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_918f23104de5168c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_918f23104de5168c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_918f23104de5168c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_918f23104de5168c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_918f23104de5168c)]
    fn reference_918f23104de5168c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_918f23104de5168c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_02af84bbe96a8312(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_02AF84BBE96A8312,
        GROUP_NAME,
        "count_rust_0_9_a_za_02af84bbe96a8312"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_02af84bbe96a8312)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_02af84bbe96a8312)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_02af84bbe96a8312)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_02af84bbe96a8312)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_02af84bbe96a8312)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_02af84bbe96a8312)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_02af84bbe96a8312)]
    #[bench::zero_run(args = (7usize), setup = setup_native_02af84bbe96a8312)]
    #[bench::space_run(args = (8usize), setup = setup_native_02af84bbe96a8312)]
    #[bench::newline_run(args = (9usize), setup = setup_native_02af84bbe96a8312)]
    #[bench::alternating(args = (10usize), setup = setup_native_02af84bbe96a8312)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_02af84bbe96a8312)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_02af84bbe96a8312)]
    fn native_02af84bbe96a8312(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_02af84bbe96a8312"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02af84bbe96a8312(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02AF84BBE96A8312,
        GROUP_NAME,
        "count_rust_0_9_a_za_02af84bbe96a8312"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02af84bbe96a8312)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02af84bbe96a8312)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02af84bbe96a8312)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02af84bbe96a8312)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02af84bbe96a8312)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02af84bbe96a8312)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02af84bbe96a8312)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02af84bbe96a8312)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02af84bbe96a8312)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02af84bbe96a8312)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02af84bbe96a8312)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02af84bbe96a8312)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02af84bbe96a8312)]
    fn reference_02af84bbe96a8312(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02af84bbe96a8312"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f3c45bd2ef9f920c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F3C45BD2EF9F920C,
        GROUP_NAME,
        "count_rust_a_s_s_b_f3c45bd2ef9f920c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f3c45bd2ef9f920c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f3c45bd2ef9f920c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f3c45bd2ef9f920c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f3c45bd2ef9f920c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f3c45bd2ef9f920c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f3c45bd2ef9f920c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f3c45bd2ef9f920c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f3c45bd2ef9f920c)]
    #[bench::space_run(args = (8usize), setup = setup_native_f3c45bd2ef9f920c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f3c45bd2ef9f920c)]
    #[bench::alternating(args = (10usize), setup = setup_native_f3c45bd2ef9f920c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f3c45bd2ef9f920c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f3c45bd2ef9f920c)]
    fn native_f3c45bd2ef9f920c(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f3c45bd2ef9f920c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3c45bd2ef9f920c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3C45BD2EF9F920C,
        GROUP_NAME,
        "count_rust_a_s_s_b_f3c45bd2ef9f920c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3c45bd2ef9f920c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3c45bd2ef9f920c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3c45bd2ef9f920c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3c45bd2ef9f920c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3c45bd2ef9f920c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3c45bd2ef9f920c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3c45bd2ef9f920c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3c45bd2ef9f920c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3c45bd2ef9f920c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3c45bd2ef9f920c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3c45bd2ef9f920c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3c45bd2ef9f920c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3c45bd2ef9f920c)]
    fn reference_f3c45bd2ef9f920c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3c45bd2ef9f920c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_83d9953fbda61c89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_83D9953FBDA61C89,
        GROUP_NAME,
        "count_rust_w_w_z_w_83d9953fbda61c89"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_83d9953fbda61c89)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_83d9953fbda61c89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_83d9953fbda61c89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_83d9953fbda61c89)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_83d9953fbda61c89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_83d9953fbda61c89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_83d9953fbda61c89)]
    #[bench::zero_run(args = (7usize), setup = setup_native_83d9953fbda61c89)]
    #[bench::space_run(args = (8usize), setup = setup_native_83d9953fbda61c89)]
    #[bench::newline_run(args = (9usize), setup = setup_native_83d9953fbda61c89)]
    #[bench::alternating(args = (10usize), setup = setup_native_83d9953fbda61c89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_83d9953fbda61c89)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_83d9953fbda61c89)]
    fn native_83d9953fbda61c89(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_83d9953fbda61c89"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_83d9953fbda61c89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_83D9953FBDA61C89,
        GROUP_NAME,
        "count_rust_w_w_z_w_83d9953fbda61c89"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_83d9953fbda61c89)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_83d9953fbda61c89)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_83d9953fbda61c89)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_83d9953fbda61c89)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_83d9953fbda61c89)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_83d9953fbda61c89)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_83d9953fbda61c89)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_83d9953fbda61c89)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_83d9953fbda61c89)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_83d9953fbda61c89)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_83d9953fbda61c89)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_83d9953fbda61c89)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_83d9953fbda61c89)]
    fn reference_83d9953fbda61c89(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_83d9953fbda61c89"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5ad292b4131df302(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5AD292B4131DF302,
        GROUP_NAME,
        "count_rust_im_usage_options_5ad292b4131df302"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ad292b4131df302)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ad292b4131df302)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ad292b4131df302)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ad292b4131df302)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ad292b4131df302)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ad292b4131df302)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ad292b4131df302)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ad292b4131df302)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ad292b4131df302)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ad292b4131df302)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ad292b4131df302)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ad292b4131df302)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ad292b4131df302)]
    fn native_5ad292b4131df302(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ad292b4131df302"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ad292b4131df302(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5AD292B4131DF302,
        GROUP_NAME,
        "count_rust_im_usage_options_5ad292b4131df302"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ad292b4131df302)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ad292b4131df302)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ad292b4131df302)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ad292b4131df302)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ad292b4131df302)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ad292b4131df302)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ad292b4131df302)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ad292b4131df302)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ad292b4131df302)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ad292b4131df302)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ad292b4131df302)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ad292b4131df302)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ad292b4131df302)]
    fn reference_5ad292b4131df302(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ad292b4131df302"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cbfe7f696546edaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CBFE7F696546EDAF,
        GROUP_NAME,
        "count_rust_i_bpr_d_d_cbfe7f696546edaf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cbfe7f696546edaf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cbfe7f696546edaf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cbfe7f696546edaf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cbfe7f696546edaf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cbfe7f696546edaf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cbfe7f696546edaf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cbfe7f696546edaf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cbfe7f696546edaf)]
    #[bench::space_run(args = (8usize), setup = setup_native_cbfe7f696546edaf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cbfe7f696546edaf)]
    #[bench::alternating(args = (10usize), setup = setup_native_cbfe7f696546edaf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cbfe7f696546edaf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cbfe7f696546edaf)]
    fn native_cbfe7f696546edaf(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cbfe7f696546edaf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cbfe7f696546edaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CBFE7F696546EDAF,
        GROUP_NAME,
        "count_rust_i_bpr_d_d_cbfe7f696546edaf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cbfe7f696546edaf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cbfe7f696546edaf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cbfe7f696546edaf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cbfe7f696546edaf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cbfe7f696546edaf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cbfe7f696546edaf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cbfe7f696546edaf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cbfe7f696546edaf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cbfe7f696546edaf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cbfe7f696546edaf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cbfe7f696546edaf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cbfe7f696546edaf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cbfe7f696546edaf)]
    fn reference_cbfe7f696546edaf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cbfe7f696546edaf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e8073c9f76bf311a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E8073C9F76BF311A,
        GROUP_NAME,
        "count_rust_x_b_a_za_e8073c9f76bf311a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e8073c9f76bf311a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e8073c9f76bf311a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e8073c9f76bf311a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e8073c9f76bf311a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e8073c9f76bf311a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e8073c9f76bf311a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e8073c9f76bf311a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e8073c9f76bf311a)]
    #[bench::space_run(args = (8usize), setup = setup_native_e8073c9f76bf311a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e8073c9f76bf311a)]
    #[bench::alternating(args = (10usize), setup = setup_native_e8073c9f76bf311a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e8073c9f76bf311a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e8073c9f76bf311a)]
    fn native_e8073c9f76bf311a(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e8073c9f76bf311a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e8073c9f76bf311a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E8073C9F76BF311A,
        GROUP_NAME,
        "count_rust_x_b_a_za_e8073c9f76bf311a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e8073c9f76bf311a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e8073c9f76bf311a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e8073c9f76bf311a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e8073c9f76bf311a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e8073c9f76bf311a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e8073c9f76bf311a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e8073c9f76bf311a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e8073c9f76bf311a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e8073c9f76bf311a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e8073c9f76bf311a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e8073c9f76bf311a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e8073c9f76bf311a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e8073c9f76bf311a)]
    fn reference_e8073c9f76bf311a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e8073c9f76bf311a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bfeb26952d07dd2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BFEB26952D07DD2E,
        GROUP_NAME,
        "count_rust_d_see_merge_request_bfeb26952d07dd2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bfeb26952d07dd2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bfeb26952d07dd2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bfeb26952d07dd2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bfeb26952d07dd2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bfeb26952d07dd2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bfeb26952d07dd2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bfeb26952d07dd2e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bfeb26952d07dd2e)]
    #[bench::space_run(args = (8usize), setup = setup_native_bfeb26952d07dd2e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bfeb26952d07dd2e)]
    #[bench::alternating(args = (10usize), setup = setup_native_bfeb26952d07dd2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bfeb26952d07dd2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bfeb26952d07dd2e)]
    fn native_bfeb26952d07dd2e(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bfeb26952d07dd2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bfeb26952d07dd2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BFEB26952D07DD2E,
        GROUP_NAME,
        "count_rust_d_see_merge_request_bfeb26952d07dd2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bfeb26952d07dd2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bfeb26952d07dd2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bfeb26952d07dd2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bfeb26952d07dd2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bfeb26952d07dd2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bfeb26952d07dd2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bfeb26952d07dd2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bfeb26952d07dd2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bfeb26952d07dd2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bfeb26952d07dd2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bfeb26952d07dd2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bfeb26952d07dd2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bfeb26952d07dd2e)]
    fn reference_bfeb26952d07dd2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bfeb26952d07dd2e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_76e942a0dc375532(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_76E942A0DC375532, GROUP_NAME, "count_rust_s_76e942a0dc375532")]
    #[bench::empty(args = (0usize), setup = setup_native_76e942a0dc375532)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_76e942a0dc375532)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_76e942a0dc375532)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_76e942a0dc375532)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_76e942a0dc375532)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_76e942a0dc375532)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_76e942a0dc375532)]
    #[bench::zero_run(args = (7usize), setup = setup_native_76e942a0dc375532)]
    #[bench::space_run(args = (8usize), setup = setup_native_76e942a0dc375532)]
    #[bench::newline_run(args = (9usize), setup = setup_native_76e942a0dc375532)]
    #[bench::alternating(args = (10usize), setup = setup_native_76e942a0dc375532)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_76e942a0dc375532)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_76e942a0dc375532)]
    fn native_76e942a0dc375532(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_76e942a0dc375532"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_76e942a0dc375532(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_76E942A0DC375532,
        GROUP_NAME,
        "count_rust_s_76e942a0dc375532"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_76e942a0dc375532)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_76e942a0dc375532)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_76e942a0dc375532)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_76e942a0dc375532)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_76e942a0dc375532)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_76e942a0dc375532)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_76e942a0dc375532)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_76e942a0dc375532)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_76e942a0dc375532)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_76e942a0dc375532)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_76e942a0dc375532)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_76e942a0dc375532)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_76e942a0dc375532)]
    fn reference_76e942a0dc375532(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_76e942a0dc375532"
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
                criterion::BenchmarkId::new(NATIVE_6053740DF1DEA16F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6053740df1dea16f(regime);
                    bencher.iter(|| native_6053740df1dea16f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6053740DF1DEA16F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6053740df1dea16f(regime);
                    bencher.iter(|| reference_6053740df1dea16f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4E76F6E554AE5777.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4e76f6e554ae5777(regime);
                    bencher.iter(|| native_4e76f6e554ae5777(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E76F6E554AE5777.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e76f6e554ae5777(regime);
                    bencher.iter(|| reference_4e76f6e554ae5777(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0CFB9C7B035D1B08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0cfb9c7b035d1b08(regime);
                    bencher.iter(|| native_0cfb9c7b035d1b08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0CFB9C7B035D1B08.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0cfb9c7b035d1b08(regime);
                    bencher.iter(|| reference_0cfb9c7b035d1b08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_37BC5306309D1014.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_37bc5306309d1014(regime);
                    bencher.iter(|| native_37bc5306309d1014(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37BC5306309D1014.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37bc5306309d1014(regime);
                    bencher.iter(|| reference_37bc5306309d1014(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_86DDB841F5179E68.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_86ddb841f5179e68(regime);
                    bencher.iter(|| native_86ddb841f5179e68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_86DDB841F5179E68.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_86ddb841f5179e68(regime);
                    bencher.iter(|| reference_86ddb841f5179e68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_98EA4E0EDDB54CEA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_98ea4e0eddb54cea(regime);
                    bencher.iter(|| native_98ea4e0eddb54cea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98EA4E0EDDB54CEA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98ea4e0eddb54cea(regime);
                    bencher.iter(|| reference_98ea4e0eddb54cea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_918F23104DE5168C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_918f23104de5168c(regime);
                    bencher.iter(|| native_918f23104de5168c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_918F23104DE5168C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_918f23104de5168c(regime);
                    bencher.iter(|| reference_918f23104de5168c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_02AF84BBE96A8312.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_02af84bbe96a8312(regime);
                    bencher.iter(|| native_02af84bbe96a8312(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02AF84BBE96A8312.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02af84bbe96a8312(regime);
                    bencher.iter(|| reference_02af84bbe96a8312(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F3C45BD2EF9F920C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f3c45bd2ef9f920c(regime);
                    bencher.iter(|| native_f3c45bd2ef9f920c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3C45BD2EF9F920C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3c45bd2ef9f920c(regime);
                    bencher.iter(|| reference_f3c45bd2ef9f920c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_83D9953FBDA61C89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_83d9953fbda61c89(regime);
                    bencher.iter(|| native_83d9953fbda61c89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_83D9953FBDA61C89.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_83d9953fbda61c89(regime);
                    bencher.iter(|| reference_83d9953fbda61c89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5AD292B4131DF302.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ad292b4131df302(regime);
                    bencher.iter(|| native_5ad292b4131df302(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5AD292B4131DF302.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ad292b4131df302(regime);
                    bencher.iter(|| reference_5ad292b4131df302(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CBFE7F696546EDAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cbfe7f696546edaf(regime);
                    bencher.iter(|| native_cbfe7f696546edaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CBFE7F696546EDAF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cbfe7f696546edaf(regime);
                    bencher.iter(|| reference_cbfe7f696546edaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E8073C9F76BF311A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e8073c9f76bf311a(regime);
                    bencher.iter(|| native_e8073c9f76bf311a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E8073C9F76BF311A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e8073c9f76bf311a(regime);
                    bencher.iter(|| reference_e8073c9f76bf311a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BFEB26952D07DD2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bfeb26952d07dd2e(regime);
                    bencher.iter(|| native_bfeb26952d07dd2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BFEB26952D07DD2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bfeb26952d07dd2e(regime);
                    bencher.iter(|| reference_bfeb26952d07dd2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_76E942A0DC375532.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_76e942a0dc375532(regime);
                    bencher.iter(|| native_76e942a0dc375532(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_76E942A0DC375532.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_76e942a0dc375532(regime);
                    bencher.iter(|| reference_76e942a0dc375532(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_6053740DF1DEA16F , REFERENCE_6053740DF1DEA16F , NATIVE_4E76F6E554AE5777 , REFERENCE_4E76F6E554AE5777 , NATIVE_0CFB9C7B035D1B08 , REFERENCE_0CFB9C7B035D1B08 , NATIVE_37BC5306309D1014 , REFERENCE_37BC5306309D1014 , NATIVE_86DDB841F5179E68 , REFERENCE_86DDB841F5179E68 , NATIVE_98EA4E0EDDB54CEA , REFERENCE_98EA4E0EDDB54CEA , NATIVE_918F23104DE5168C , REFERENCE_918F23104DE5168C , NATIVE_02AF84BBE96A8312 , REFERENCE_02AF84BBE96A8312 , NATIVE_F3C45BD2EF9F920C , REFERENCE_F3C45BD2EF9F920C , NATIVE_83D9953FBDA61C89 , REFERENCE_83D9953FBDA61C89 , NATIVE_5AD292B4131DF302 , REFERENCE_5AD292B4131DF302 , NATIVE_CBFE7F696546EDAF , REFERENCE_CBFE7F696546EDAF , NATIVE_E8073C9F76BF311A , REFERENCE_E8073C9F76BF311A , NATIVE_BFEB26952D07DD2E , REFERENCE_BFEB26952D07DD2E , NATIVE_76E942A0DC375532 , REFERENCE_76E942A0DC375532] , } , } ,);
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
