//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_class_unicode_anchored_000";
regexity::regex!(
    Native0,
    "^[SMTWF][a-z][a-z], (\\d\\d) ([JFMASOND][a-z][a-z]) (\\d\\d\\d\\d) (\\d\\d):(\\d\\d):(\\d\\d) GMT$",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "^[SMTWF][a-z][a-z], (\\d\\d) ([JFMASOND][a-z][a-z]) (\\d\\d\\d\\d) (\\d\\d):(\\d\\d):(\\d\\d) GMT$",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^\\d\\d\\d\\d-\\d\\d-\\d\\dT\\d\\d:\\d\\d:\\d\\dZ$",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^\\d\\d\\d\\d-\\d\\d-\\d\\dT\\d\\d:\\d\\d:\\d\\dZ$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^flash_attention_(\\d)$", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^flash_attention_(\\d)$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^##\\s", dialect = Python);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^##\\s", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^\\[\\d\\d\\d\\d\\-\\d\\d-\\d\\d ",
    dialect = Python
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^\\[\\d\\d\\d\\d\\-\\d\\d-\\d\\d ", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
static ENTRIES: [support::Entry; 5usize] = [
    support::Entry {
        local: 0usize,
        index: 11220usize,
        id: "5502bf18ae06ae7a",
        pattern: "^[SMTWF][a-z][a-z], (\\d\\d) ([JFMASOND][a-z][a-z]) (\\d\\d\\d\\d) (\\d\\d):(\\d\\d):(\\d\\d) GMT$",
        engine: "Python re",
        url: "https://github.com/python/cpython/blob/e2118b0ac21191bfeecdc97758a87d88ffdda154/Lib/http/cookiejar.py#L207",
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
        index: 15383usize,
        id: "55353993b89bc8d3",
        pattern: "^\\d\\d\\d\\d-\\d\\d-\\d\\dT\\d\\d:\\d\\d:\\d\\dZ$",
        engine: "Python re",
        url: "https://github.com/samarinalexz/progect-skill/blob/acdfdbf5d2f1f527e7bf4a08750c8ee1f3b7910c/NewsPaper/venv/Lib/site-packages/openid/extensions/draft/pape5.py#L35",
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
        index: 12518usize,
        id: "91449596f465aabe",
        pattern: "^flash_attention_(\\d)$",
        engine: "Python re",
        url: "https://github.com/huggingface/transformers/blob/6ec0f83563f56335d4227354614459a01d76ba0d/src/transformers/modeling_utils.py#L1947",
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
        index: 15341usize,
        id: "d3ccdb32f3466dde",
        pattern: "^##\\s",
        engine: "Python re",
        url: "https://github.com/CSalcedoDataBI/dax-for-agents/blob/1df40774fb1814232af16338d54612ade4b09c59/skills/dax-reference/scripts/sync_query_docs.py#L28",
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
        index: 11924usize,
        id: "9e84f02402121992",
        pattern: "^\\[\\d\\d\\d\\d\\-\\d\\d-\\d\\d ",
        engine: "Python re",
        url: "https://github.com/celery/celery/blob/8d2bccca0478cad48f31a75eaebc0ce389f65425/celery/bin/logtool.py#L12",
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
];
mod measurements {
    use super::*;
    fn setup_native_5502bf18ae06ae7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5502BF18AE06AE7A,
        GROUP_NAME,
        "count_python_smtwf_a_z_a_5502bf18ae06ae7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5502bf18ae06ae7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5502bf18ae06ae7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5502bf18ae06ae7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5502bf18ae06ae7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5502bf18ae06ae7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5502bf18ae06ae7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5502bf18ae06ae7a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5502bf18ae06ae7a)]
    #[bench::space_run(args = (8usize), setup = setup_native_5502bf18ae06ae7a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5502bf18ae06ae7a)]
    #[bench::alternating(args = (10usize), setup = setup_native_5502bf18ae06ae7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5502bf18ae06ae7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5502bf18ae06ae7a)]
    fn native_5502bf18ae06ae7a(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5502bf18ae06ae7a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5502bf18ae06ae7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5502BF18AE06AE7A,
        GROUP_NAME,
        "count_rust_smtwf_a_z_a_5502bf18ae06ae7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5502bf18ae06ae7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5502bf18ae06ae7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5502bf18ae06ae7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5502bf18ae06ae7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5502bf18ae06ae7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5502bf18ae06ae7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5502bf18ae06ae7a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5502bf18ae06ae7a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5502bf18ae06ae7a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5502bf18ae06ae7a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5502bf18ae06ae7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5502bf18ae06ae7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5502bf18ae06ae7a)]
    fn rust_5502bf18ae06ae7a(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5502bf18ae06ae7a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5502bf18ae06ae7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5502BF18AE06AE7A,
        GROUP_NAME,
        "count_rust_smtwf_a_z_a_5502bf18ae06ae7a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5502bf18ae06ae7a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5502bf18ae06ae7a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5502bf18ae06ae7a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5502bf18ae06ae7a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5502bf18ae06ae7a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5502bf18ae06ae7a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5502bf18ae06ae7a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5502bf18ae06ae7a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5502bf18ae06ae7a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5502bf18ae06ae7a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5502bf18ae06ae7a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5502bf18ae06ae7a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5502bf18ae06ae7a)]
    fn reference_5502bf18ae06ae7a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5502bf18ae06ae7a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_55353993b89bc8d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_55353993B89BC8D3,
        GROUP_NAME,
        "count_python_d_d_d_d_55353993b89bc8d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_55353993b89bc8d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_55353993b89bc8d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_55353993b89bc8d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_55353993b89bc8d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_55353993b89bc8d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_55353993b89bc8d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_55353993b89bc8d3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_55353993b89bc8d3)]
    #[bench::space_run(args = (8usize), setup = setup_native_55353993b89bc8d3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_55353993b89bc8d3)]
    #[bench::alternating(args = (10usize), setup = setup_native_55353993b89bc8d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_55353993b89bc8d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_55353993b89bc8d3)]
    fn native_55353993b89bc8d3(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_55353993b89bc8d3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_55353993b89bc8d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_55353993B89BC8D3,
        GROUP_NAME,
        "count_rust_d_d_d_d_55353993b89bc8d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_55353993b89bc8d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_55353993b89bc8d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_55353993b89bc8d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_55353993b89bc8d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_55353993b89bc8d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_55353993b89bc8d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_55353993b89bc8d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_55353993b89bc8d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_55353993b89bc8d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_55353993b89bc8d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_55353993b89bc8d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_55353993b89bc8d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_55353993b89bc8d3)]
    fn rust_55353993b89bc8d3(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_55353993b89bc8d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_55353993b89bc8d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_55353993B89BC8D3,
        GROUP_NAME,
        "count_rust_d_d_d_d_55353993b89bc8d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_55353993b89bc8d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_55353993b89bc8d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_55353993b89bc8d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_55353993b89bc8d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_55353993b89bc8d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_55353993b89bc8d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_55353993b89bc8d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_55353993b89bc8d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_55353993b89bc8d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_55353993b89bc8d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_55353993b89bc8d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_55353993b89bc8d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_55353993b89bc8d3)]
    fn reference_55353993b89bc8d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_55353993b89bc8d3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_91449596f465aabe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_91449596F465AABE,
        GROUP_NAME,
        "count_python_flash_attention_d_91449596f465aabe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_91449596f465aabe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_91449596f465aabe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_91449596f465aabe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_91449596f465aabe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_91449596f465aabe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_91449596f465aabe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_91449596f465aabe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_91449596f465aabe)]
    #[bench::space_run(args = (8usize), setup = setup_native_91449596f465aabe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_91449596f465aabe)]
    #[bench::alternating(args = (10usize), setup = setup_native_91449596f465aabe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_91449596f465aabe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_91449596f465aabe)]
    fn native_91449596f465aabe(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_91449596f465aabe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_91449596f465aabe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_91449596F465AABE,
        GROUP_NAME,
        "count_rust_flash_attention_d_91449596f465aabe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_91449596f465aabe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_91449596f465aabe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_91449596f465aabe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_91449596f465aabe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_91449596f465aabe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_91449596f465aabe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_91449596f465aabe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_91449596f465aabe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_91449596f465aabe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_91449596f465aabe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_91449596f465aabe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_91449596f465aabe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_91449596f465aabe)]
    fn rust_91449596f465aabe(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_91449596f465aabe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_91449596f465aabe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_91449596F465AABE,
        GROUP_NAME,
        "count_rust_flash_attention_d_91449596f465aabe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_91449596f465aabe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_91449596f465aabe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_91449596f465aabe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_91449596f465aabe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_91449596f465aabe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_91449596f465aabe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_91449596f465aabe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_91449596f465aabe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_91449596f465aabe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_91449596f465aabe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_91449596f465aabe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_91449596f465aabe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_91449596f465aabe)]
    fn reference_91449596f465aabe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_91449596f465aabe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d3ccdb32f3466dde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_D3CCDB32F3466DDE, GROUP_NAME, "count_python_s_d3ccdb32f3466dde")]
    #[bench::empty(args = (0usize), setup = setup_native_d3ccdb32f3466dde)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d3ccdb32f3466dde)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d3ccdb32f3466dde)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d3ccdb32f3466dde)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d3ccdb32f3466dde)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d3ccdb32f3466dde)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d3ccdb32f3466dde)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d3ccdb32f3466dde)]
    #[bench::space_run(args = (8usize), setup = setup_native_d3ccdb32f3466dde)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d3ccdb32f3466dde)]
    #[bench::alternating(args = (10usize), setup = setup_native_d3ccdb32f3466dde)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d3ccdb32f3466dde)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d3ccdb32f3466dde)]
    fn native_d3ccdb32f3466dde(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d3ccdb32f3466dde"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d3ccdb32f3466dde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D3CCDB32F3466DDE, GROUP_NAME, "count_rust_s_d3ccdb32f3466dde")]
    #[bench::empty(args = (0usize), setup = setup_rust_d3ccdb32f3466dde)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d3ccdb32f3466dde)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d3ccdb32f3466dde)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d3ccdb32f3466dde)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d3ccdb32f3466dde)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d3ccdb32f3466dde)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d3ccdb32f3466dde)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d3ccdb32f3466dde)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d3ccdb32f3466dde)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d3ccdb32f3466dde)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d3ccdb32f3466dde)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d3ccdb32f3466dde)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d3ccdb32f3466dde)]
    fn rust_d3ccdb32f3466dde(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d3ccdb32f3466dde"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d3ccdb32f3466dde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D3CCDB32F3466DDE,
        GROUP_NAME,
        "count_rust_s_d3ccdb32f3466dde"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d3ccdb32f3466dde)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d3ccdb32f3466dde)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d3ccdb32f3466dde)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d3ccdb32f3466dde)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d3ccdb32f3466dde)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d3ccdb32f3466dde)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d3ccdb32f3466dde)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d3ccdb32f3466dde)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d3ccdb32f3466dde)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d3ccdb32f3466dde)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d3ccdb32f3466dde)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d3ccdb32f3466dde)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d3ccdb32f3466dde)]
    fn reference_d3ccdb32f3466dde(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d3ccdb32f3466dde"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e84f02402121992(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9E84F02402121992,
        GROUP_NAME,
        "count_rust_d_d_d_d_9e84f02402121992"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9e84f02402121992)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e84f02402121992)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e84f02402121992)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e84f02402121992)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e84f02402121992)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e84f02402121992)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e84f02402121992)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e84f02402121992)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e84f02402121992)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e84f02402121992)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e84f02402121992)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e84f02402121992)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e84f02402121992)]
    fn rust_9e84f02402121992(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e84f02402121992"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e84f02402121992(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E84F02402121992,
        GROUP_NAME,
        "count_rust_d_d_d_d_9e84f02402121992"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e84f02402121992)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e84f02402121992)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e84f02402121992)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e84f02402121992)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e84f02402121992)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e84f02402121992)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e84f02402121992)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e84f02402121992)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e84f02402121992)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e84f02402121992)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e84f02402121992)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e84f02402121992)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e84f02402121992)]
    fn reference_9e84f02402121992(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e84f02402121992"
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
                criterion::BenchmarkId::new(NATIVE_5502BF18AE06AE7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5502bf18ae06ae7a(regime);
                    bencher.iter(|| native_5502bf18ae06ae7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5502BF18AE06AE7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5502bf18ae06ae7a(regime);
                    bencher.iter(|| rust_5502bf18ae06ae7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5502BF18AE06AE7A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5502bf18ae06ae7a(regime);
                    bencher.iter(|| reference_5502bf18ae06ae7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_55353993B89BC8D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_55353993b89bc8d3(regime);
                    bencher.iter(|| native_55353993b89bc8d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_55353993B89BC8D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_55353993b89bc8d3(regime);
                    bencher.iter(|| rust_55353993b89bc8d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_55353993B89BC8D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_55353993b89bc8d3(regime);
                    bencher.iter(|| reference_55353993b89bc8d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_91449596F465AABE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_91449596f465aabe(regime);
                    bencher.iter(|| native_91449596f465aabe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_91449596F465AABE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_91449596f465aabe(regime);
                    bencher.iter(|| rust_91449596f465aabe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_91449596F465AABE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_91449596f465aabe(regime);
                    bencher.iter(|| reference_91449596f465aabe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D3CCDB32F3466DDE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d3ccdb32f3466dde(regime);
                    bencher.iter(|| native_d3ccdb32f3466dde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D3CCDB32F3466DDE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d3ccdb32f3466dde(regime);
                    bencher.iter(|| rust_d3ccdb32f3466dde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D3CCDB32F3466DDE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d3ccdb32f3466dde(regime);
                    bencher.iter(|| reference_d3ccdb32f3466dde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E84F02402121992.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e84f02402121992(regime);
                    bencher.iter(|| rust_9e84f02402121992(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E84F02402121992.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e84f02402121992(regime);
                    bencher.iter(|| reference_9e84f02402121992(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_5502BF18AE06AE7A , RUST_5502BF18AE06AE7A , REFERENCE_5502BF18AE06AE7A , NATIVE_55353993B89BC8D3 , RUST_55353993B89BC8D3 , REFERENCE_55353993B89BC8D3 , NATIVE_91449596F465AABE , RUST_91449596F465AABE , REFERENCE_91449596F465AABE , NATIVE_D3CCDB32F3466DDE , RUST_D3CCDB32F3466DDE , REFERENCE_D3CCDB32F3466DDE , RUST_9E84F02402121992 , REFERENCE_9E84F02402121992] , } , } ,);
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
