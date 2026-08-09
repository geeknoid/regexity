//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_class_ascii_001";
regexity::regex!(Native0, "[\"\\:<>|*?\\\\/\\r\\n]", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "[\"\\:<>|*?\\\\/\\r\\n]", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "[\\x00-\\x1f\\x7f]", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "[\\x00-\\x1f\\x7f]", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "[SaUO]", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "[SaUO]", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "[\\x00-\\x20\\x7F]", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "[\\x00-\\x20\\x7F]", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "[/\\\\ ]", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "[/\\\\ ]", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "[:;<>|*\" ]", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "[:;<>|*\" ]", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
static ENTRIES: [support::Entry; 6usize] = [
    support::Entry {
        local: 0usize,
        index: 15385usize,
        id: "7e1c464516a36ddf",
        pattern: "[\"\\:<>|*?\\\\/\\r\\n]",
        engine: "Python re",
        url: "https://github.com/DataDog/integrations-core/blob/5b92c18095acdfbdae2ea3dc3a34c2dfbb21b0c4/ddev/src/ddev/cli/ci/tests/messages.py#L24",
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
        index: 5813usize,
        id: "91dec7b4c6bf7fca",
        pattern: "[\\x00-\\x1f\\x7f]",
        engine: "Python re",
        url: "https://github.com/aio-libs/aiohttp/blob/eb38b3cad06db0111bcfc637fae5bc6dfaa88ae9/aiohttp/http_parser.py#L89",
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
        index: 15021usize,
        id: "bf6c5894be64d2e5",
        pattern: "[SaUO]",
        engine: "Python re",
        url: "https://github.com/ZiyuGuo99/Point-Bind_Point-LLM/blob/7a0448b11939110643b752eb11b31934fba66571/data/dataset_3d.py#L296",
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
        index: 5817usize,
        id: "cc4de5fd61f61d79",
        pattern: "[\\x00-\\x20\\x7F]",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/email/_header_value_parser.py#L1007",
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
        index: 15599usize,
        id: "ef19616274d51b20",
        pattern: "[/\\\\ ]",
        engine: "Python re",
        url: "https://github.com/Aastha-Rajput/TRIPTROVE/blob/e293464c34ae10d005497e0db8ef96546db08452/python/venv/Lib/site-packages/pip/_vendor/pygments/util.py#L15",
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
        index: 5530usize,
        id: "fee435ce3e42ac1e",
        pattern: "[:;<>|*\" ]",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/transforms/post_transforms/images.py#L31",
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
];
mod measurements {
    use super::*;
    fn setup_rust_7e1c464516a36ddf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7E1C464516A36DDF, GROUP_NAME, "count_rust_r_n_7e1c464516a36ddf")]
    #[bench::empty(args = (0usize), setup = setup_rust_7e1c464516a36ddf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e1c464516a36ddf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e1c464516a36ddf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e1c464516a36ddf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e1c464516a36ddf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e1c464516a36ddf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e1c464516a36ddf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e1c464516a36ddf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e1c464516a36ddf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e1c464516a36ddf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e1c464516a36ddf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e1c464516a36ddf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e1c464516a36ddf)]
    fn rust_7e1c464516a36ddf(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e1c464516a36ddf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e1c464516a36ddf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E1C464516A36DDF,
        GROUP_NAME,
        "count_rust_r_n_7e1c464516a36ddf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e1c464516a36ddf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e1c464516a36ddf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e1c464516a36ddf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e1c464516a36ddf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e1c464516a36ddf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e1c464516a36ddf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e1c464516a36ddf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e1c464516a36ddf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e1c464516a36ddf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e1c464516a36ddf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e1c464516a36ddf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e1c464516a36ddf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e1c464516a36ddf)]
    fn reference_7e1c464516a36ddf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e1c464516a36ddf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_91dec7b4c6bf7fca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_91DEC7B4C6BF7FCA,
        GROUP_NAME,
        "count_rust_x00_x1f_x7f_91dec7b4c6bf7fca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_91dec7b4c6bf7fca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_91dec7b4c6bf7fca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_91dec7b4c6bf7fca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_91dec7b4c6bf7fca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_91dec7b4c6bf7fca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_91dec7b4c6bf7fca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_91dec7b4c6bf7fca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_91dec7b4c6bf7fca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_91dec7b4c6bf7fca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_91dec7b4c6bf7fca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_91dec7b4c6bf7fca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_91dec7b4c6bf7fca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_91dec7b4c6bf7fca)]
    fn rust_91dec7b4c6bf7fca(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_91dec7b4c6bf7fca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_91dec7b4c6bf7fca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_91DEC7B4C6BF7FCA,
        GROUP_NAME,
        "count_rust_x00_x1f_x7f_91dec7b4c6bf7fca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_91dec7b4c6bf7fca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_91dec7b4c6bf7fca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_91dec7b4c6bf7fca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_91dec7b4c6bf7fca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_91dec7b4c6bf7fca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_91dec7b4c6bf7fca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_91dec7b4c6bf7fca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_91dec7b4c6bf7fca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_91dec7b4c6bf7fca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_91dec7b4c6bf7fca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_91dec7b4c6bf7fca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_91dec7b4c6bf7fca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_91dec7b4c6bf7fca)]
    fn reference_91dec7b4c6bf7fca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_91dec7b4c6bf7fca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf6c5894be64d2e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BF6C5894BE64D2E5, GROUP_NAME, "count_rust_sauo_bf6c5894be64d2e5")]
    #[bench::empty(args = (0usize), setup = setup_rust_bf6c5894be64d2e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf6c5894be64d2e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf6c5894be64d2e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf6c5894be64d2e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf6c5894be64d2e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf6c5894be64d2e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf6c5894be64d2e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf6c5894be64d2e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf6c5894be64d2e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf6c5894be64d2e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf6c5894be64d2e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf6c5894be64d2e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf6c5894be64d2e5)]
    fn rust_bf6c5894be64d2e5(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf6c5894be64d2e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf6c5894be64d2e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF6C5894BE64D2E5,
        GROUP_NAME,
        "count_rust_sauo_bf6c5894be64d2e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf6c5894be64d2e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf6c5894be64d2e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf6c5894be64d2e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf6c5894be64d2e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf6c5894be64d2e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf6c5894be64d2e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf6c5894be64d2e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf6c5894be64d2e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf6c5894be64d2e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf6c5894be64d2e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf6c5894be64d2e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf6c5894be64d2e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf6c5894be64d2e5)]
    fn reference_bf6c5894be64d2e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf6c5894be64d2e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc4de5fd61f61d79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC4DE5FD61F61D79,
        GROUP_NAME,
        "count_rust_x00_x20_x7f_cc4de5fd61f61d79"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc4de5fd61f61d79)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc4de5fd61f61d79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc4de5fd61f61d79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc4de5fd61f61d79)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc4de5fd61f61d79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc4de5fd61f61d79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc4de5fd61f61d79)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc4de5fd61f61d79)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc4de5fd61f61d79)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc4de5fd61f61d79)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc4de5fd61f61d79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc4de5fd61f61d79)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc4de5fd61f61d79)]
    fn rust_cc4de5fd61f61d79(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc4de5fd61f61d79"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc4de5fd61f61d79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC4DE5FD61F61D79,
        GROUP_NAME,
        "count_rust_x00_x20_x7f_cc4de5fd61f61d79"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc4de5fd61f61d79)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc4de5fd61f61d79)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc4de5fd61f61d79)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc4de5fd61f61d79)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc4de5fd61f61d79)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc4de5fd61f61d79)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc4de5fd61f61d79)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc4de5fd61f61d79)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc4de5fd61f61d79)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc4de5fd61f61d79)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc4de5fd61f61d79)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc4de5fd61f61d79)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc4de5fd61f61d79)]
    fn reference_cc4de5fd61f61d79(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc4de5fd61f61d79"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef19616274d51b20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF19616274D51B20,
        GROUP_NAME,
        "count_rust_pattern_ef19616274d51b20"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef19616274d51b20)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef19616274d51b20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef19616274d51b20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef19616274d51b20)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef19616274d51b20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef19616274d51b20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef19616274d51b20)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef19616274d51b20)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef19616274d51b20)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef19616274d51b20)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef19616274d51b20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef19616274d51b20)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef19616274d51b20)]
    fn rust_ef19616274d51b20(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef19616274d51b20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef19616274d51b20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF19616274D51B20,
        GROUP_NAME,
        "count_rust_pattern_ef19616274d51b20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef19616274d51b20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef19616274d51b20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef19616274d51b20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef19616274d51b20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef19616274d51b20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef19616274d51b20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef19616274d51b20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef19616274d51b20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef19616274d51b20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef19616274d51b20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef19616274d51b20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef19616274d51b20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef19616274d51b20)]
    fn reference_ef19616274d51b20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef19616274d51b20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fee435ce3e42ac1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FEE435CE3E42AC1E,
        GROUP_NAME,
        "count_rust_pattern_fee435ce3e42ac1e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fee435ce3e42ac1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fee435ce3e42ac1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fee435ce3e42ac1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fee435ce3e42ac1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fee435ce3e42ac1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fee435ce3e42ac1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fee435ce3e42ac1e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fee435ce3e42ac1e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fee435ce3e42ac1e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fee435ce3e42ac1e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fee435ce3e42ac1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fee435ce3e42ac1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fee435ce3e42ac1e)]
    fn rust_fee435ce3e42ac1e(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fee435ce3e42ac1e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fee435ce3e42ac1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FEE435CE3E42AC1E,
        GROUP_NAME,
        "count_rust_pattern_fee435ce3e42ac1e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fee435ce3e42ac1e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fee435ce3e42ac1e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fee435ce3e42ac1e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fee435ce3e42ac1e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fee435ce3e42ac1e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fee435ce3e42ac1e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fee435ce3e42ac1e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fee435ce3e42ac1e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fee435ce3e42ac1e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fee435ce3e42ac1e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fee435ce3e42ac1e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fee435ce3e42ac1e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fee435ce3e42ac1e)]
    fn reference_fee435ce3e42ac1e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fee435ce3e42ac1e"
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
                criterion::BenchmarkId::new(RUST_7E1C464516A36DDF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e1c464516a36ddf(regime);
                    bencher.iter(|| rust_7e1c464516a36ddf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E1C464516A36DDF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e1c464516a36ddf(regime);
                    bencher.iter(|| reference_7e1c464516a36ddf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_91DEC7B4C6BF7FCA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_91dec7b4c6bf7fca(regime);
                    bencher.iter(|| rust_91dec7b4c6bf7fca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_91DEC7B4C6BF7FCA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_91dec7b4c6bf7fca(regime);
                    bencher.iter(|| reference_91dec7b4c6bf7fca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF6C5894BE64D2E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf6c5894be64d2e5(regime);
                    bencher.iter(|| rust_bf6c5894be64d2e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF6C5894BE64D2E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf6c5894be64d2e5(regime);
                    bencher.iter(|| reference_bf6c5894be64d2e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC4DE5FD61F61D79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc4de5fd61f61d79(regime);
                    bencher.iter(|| rust_cc4de5fd61f61d79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC4DE5FD61F61D79.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc4de5fd61f61d79(regime);
                    bencher.iter(|| reference_cc4de5fd61f61d79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF19616274D51B20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef19616274d51b20(regime);
                    bencher.iter(|| rust_ef19616274d51b20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF19616274D51B20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef19616274d51b20(regime);
                    bencher.iter(|| reference_ef19616274d51b20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FEE435CE3E42AC1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fee435ce3e42ac1e(regime);
                    bencher.iter(|| rust_fee435ce3e42ac1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FEE435CE3E42AC1E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fee435ce3e42ac1e(regime);
                    bencher.iter(|| reference_fee435ce3e42ac1e(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_7E1C464516A36DDF , REFERENCE_7E1C464516A36DDF , RUST_91DEC7B4C6BF7FCA , REFERENCE_91DEC7B4C6BF7FCA , RUST_BF6C5894BE64D2E5 , REFERENCE_BF6C5894BE64D2E5 , RUST_CC4DE5FD61F61D79 , REFERENCE_CC4DE5FD61F61D79 , RUST_EF19616274D51B20 , REFERENCE_EF19616274D51B20 , RUST_FEE435CE3E42AC1E , REFERENCE_FEE435CE3E42AC1E] , } , } ,);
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
