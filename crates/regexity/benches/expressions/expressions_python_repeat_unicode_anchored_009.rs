//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_unicode_anchored_009";
regexity::regex!(Native0, "-v\\d+$", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "-v\\d+$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "<div[^>]+\\bclass=[\\'\"][^\\'\"]*art19-web-player[^\\'\"]*[\\'\"][^>]+\\bdata-series-id=[\\'\"]([\\w-]+)[\\'\"]",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "<div[^>]+\\bclass=[\\'\"][^\\'\"]*art19-web-player[^\\'\"]*[\\'\"][^>]+\\bdata-series-id=[\\'\"]([\\w-]+)[\\'\"]",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, " \\(line \\d+\\)$", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, " \\(line \\d+\\)$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "\\*\\*Full Changelog\\*\\*: https://.*$",
    dialect = Python
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "\\*\\*Full Changelog\\*\\*: https://.*$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "@\\s*latest$", dialect = Python);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "@\\s*latest$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "intent\\s*\\(.*?\\bcallback\\b", dialect = Python);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "intent\\s*\\(.*?\\bcallback\\b", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\)\\s*->\\s.*$", dialect = Python);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\)\\s*->\\s.*$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
static ENTRIES: [support::Entry; 7usize] = [
    support::Entry {
        local: 0usize,
        index: 15007usize,
        id: "acac3bc9420e6a4d",
        pattern: "-v\\d+$",
        engine: "Python re",
        url: "https://github.com/alexfrom0815/Online-3D-BPP-PCT/blob/5e7b4238b18310af4529e0f85157d17de605850c/wrapper/benchmarks.py#L10",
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
        index: 4384usize,
        id: "e835c893ee783d96",
        pattern: "<div[^>]+\\bclass=[\\'\"][^\\'\"]*art19-web-player[^\\'\"]*[\\'\"][^>]+\\bdata-series-id=[\\'\"]([\\w-]+)[\\'\"]",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/yt_dlp/extractor/art19.py#L278",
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
        index: 15609usize,
        id: "b51ebc725601e4a1",
        pattern: " \\(line \\d+\\)$",
        engine: "Python re",
        url: "https://github.com/AkshaiSivan/Face-Recognition-System/blob/057572064a8b3254c1c1918ad42379dff96c0ac1/.venv/Lib/site-packages/piptools/writer.py#L50",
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
        index: 6563usize,
        id: "7731eb17de0644d1",
        pattern: "\\*\\*Full Changelog\\*\\*: https://.*$",
        engine: "Python re",
        url: "https://github.com/pydantic/pydantic/blob/952c239fadf1f64e5d29cbf15d1696548d8ac53c/release/prepare.py#L91",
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
        index: 4558usize,
        id: "fddeb4ebf091fe89",
        pattern: "@\\s*latest$",
        engine: "Python re",
        url: "https://github.com/python-poetry/poetry/blob/5370f1397073fb885f2ad80816d03fc07c81c978/src/poetry/console/commands/init.py#L478",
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
        index: 13482usize,
        id: "7bd4859c4599634a",
        pattern: "intent\\s*\\(.*?\\bcallback\\b",
        engine: "Python re",
        url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/crackfortran.py#L943",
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
        index: 6553usize,
        id: "c1c50a155457273f",
        pattern: "\\)\\s*->\\s.*$",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/autosummary/__init__.py#L465",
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
];
mod measurements {
    use super::*;
    fn setup_native_acac3bc9420e6a4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ACAC3BC9420E6A4D,
        GROUP_NAME,
        "count_python_v_d_acac3bc9420e6a4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_acac3bc9420e6a4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_acac3bc9420e6a4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_acac3bc9420e6a4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_acac3bc9420e6a4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_acac3bc9420e6a4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_acac3bc9420e6a4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_acac3bc9420e6a4d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_acac3bc9420e6a4d)]
    #[bench::space_run(args = (8usize), setup = setup_native_acac3bc9420e6a4d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_acac3bc9420e6a4d)]
    #[bench::alternating(args = (10usize), setup = setup_native_acac3bc9420e6a4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_acac3bc9420e6a4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_acac3bc9420e6a4d)]
    fn native_acac3bc9420e6a4d(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_acac3bc9420e6a4d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_acac3bc9420e6a4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_ACAC3BC9420E6A4D, GROUP_NAME, "count_rust_v_d_acac3bc9420e6a4d")]
    #[bench::empty(args = (0usize), setup = setup_rust_acac3bc9420e6a4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_acac3bc9420e6a4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_acac3bc9420e6a4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_acac3bc9420e6a4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_acac3bc9420e6a4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_acac3bc9420e6a4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_acac3bc9420e6a4d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_acac3bc9420e6a4d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_acac3bc9420e6a4d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_acac3bc9420e6a4d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_acac3bc9420e6a4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_acac3bc9420e6a4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_acac3bc9420e6a4d)]
    fn rust_acac3bc9420e6a4d(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_acac3bc9420e6a4d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_acac3bc9420e6a4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ACAC3BC9420E6A4D,
        GROUP_NAME,
        "count_rust_v_d_acac3bc9420e6a4d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_acac3bc9420e6a4d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_acac3bc9420e6a4d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_acac3bc9420e6a4d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_acac3bc9420e6a4d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_acac3bc9420e6a4d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_acac3bc9420e6a4d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_acac3bc9420e6a4d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_acac3bc9420e6a4d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_acac3bc9420e6a4d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_acac3bc9420e6a4d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_acac3bc9420e6a4d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_acac3bc9420e6a4d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_acac3bc9420e6a4d)]
    fn reference_acac3bc9420e6a4d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_acac3bc9420e6a4d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e835c893ee783d96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E835C893EE783D96,
        GROUP_NAME,
        "count_python_div_bclass_art19_web_e835c893ee783d96"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e835c893ee783d96)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e835c893ee783d96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e835c893ee783d96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e835c893ee783d96)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e835c893ee783d96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e835c893ee783d96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e835c893ee783d96)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e835c893ee783d96)]
    #[bench::space_run(args = (8usize), setup = setup_native_e835c893ee783d96)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e835c893ee783d96)]
    #[bench::alternating(args = (10usize), setup = setup_native_e835c893ee783d96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e835c893ee783d96)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e835c893ee783d96)]
    fn native_e835c893ee783d96(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e835c893ee783d96"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e835c893ee783d96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E835C893EE783D96,
        GROUP_NAME,
        "count_rust_div_bclass_art19_web_e835c893ee783d96"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e835c893ee783d96)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e835c893ee783d96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e835c893ee783d96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e835c893ee783d96)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e835c893ee783d96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e835c893ee783d96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e835c893ee783d96)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e835c893ee783d96)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e835c893ee783d96)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e835c893ee783d96)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e835c893ee783d96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e835c893ee783d96)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e835c893ee783d96)]
    fn rust_e835c893ee783d96(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e835c893ee783d96"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e835c893ee783d96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E835C893EE783D96,
        GROUP_NAME,
        "count_rust_div_bclass_art19_web_e835c893ee783d96"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e835c893ee783d96)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e835c893ee783d96)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e835c893ee783d96)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e835c893ee783d96)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e835c893ee783d96)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e835c893ee783d96)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e835c893ee783d96)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e835c893ee783d96)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e835c893ee783d96)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e835c893ee783d96)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e835c893ee783d96)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e835c893ee783d96)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e835c893ee783d96)]
    fn reference_e835c893ee783d96(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e835c893ee783d96"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b51ebc725601e4a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B51EBC725601E4A1,
        GROUP_NAME,
        "count_python_line_d_b51ebc725601e4a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b51ebc725601e4a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b51ebc725601e4a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b51ebc725601e4a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b51ebc725601e4a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b51ebc725601e4a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b51ebc725601e4a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b51ebc725601e4a1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b51ebc725601e4a1)]
    #[bench::space_run(args = (8usize), setup = setup_native_b51ebc725601e4a1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b51ebc725601e4a1)]
    #[bench::alternating(args = (10usize), setup = setup_native_b51ebc725601e4a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b51ebc725601e4a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b51ebc725601e4a1)]
    fn native_b51ebc725601e4a1(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b51ebc725601e4a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b51ebc725601e4a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B51EBC725601E4A1,
        GROUP_NAME,
        "count_rust_line_d_b51ebc725601e4a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b51ebc725601e4a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b51ebc725601e4a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b51ebc725601e4a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b51ebc725601e4a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b51ebc725601e4a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b51ebc725601e4a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b51ebc725601e4a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b51ebc725601e4a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b51ebc725601e4a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b51ebc725601e4a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b51ebc725601e4a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b51ebc725601e4a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b51ebc725601e4a1)]
    fn rust_b51ebc725601e4a1(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b51ebc725601e4a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b51ebc725601e4a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B51EBC725601E4A1,
        GROUP_NAME,
        "count_rust_line_d_b51ebc725601e4a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b51ebc725601e4a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b51ebc725601e4a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b51ebc725601e4a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b51ebc725601e4a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b51ebc725601e4a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b51ebc725601e4a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b51ebc725601e4a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b51ebc725601e4a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b51ebc725601e4a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b51ebc725601e4a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b51ebc725601e4a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b51ebc725601e4a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b51ebc725601e4a1)]
    fn reference_b51ebc725601e4a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b51ebc725601e4a1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7731eb17de0644d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7731EB17DE0644D1,
        GROUP_NAME,
        "count_python_full_changelog_https_7731eb17de0644d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7731eb17de0644d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7731eb17de0644d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7731eb17de0644d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7731eb17de0644d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7731eb17de0644d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7731eb17de0644d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7731eb17de0644d1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7731eb17de0644d1)]
    #[bench::space_run(args = (8usize), setup = setup_native_7731eb17de0644d1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7731eb17de0644d1)]
    #[bench::alternating(args = (10usize), setup = setup_native_7731eb17de0644d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7731eb17de0644d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7731eb17de0644d1)]
    fn native_7731eb17de0644d1(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7731eb17de0644d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7731eb17de0644d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7731EB17DE0644D1,
        GROUP_NAME,
        "count_rust_full_changelog_https_7731eb17de0644d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7731eb17de0644d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7731eb17de0644d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7731eb17de0644d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7731eb17de0644d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7731eb17de0644d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7731eb17de0644d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7731eb17de0644d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7731eb17de0644d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7731eb17de0644d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7731eb17de0644d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7731eb17de0644d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7731eb17de0644d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7731eb17de0644d1)]
    fn rust_7731eb17de0644d1(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7731eb17de0644d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7731eb17de0644d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7731EB17DE0644D1,
        GROUP_NAME,
        "count_rust_full_changelog_https_7731eb17de0644d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7731eb17de0644d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7731eb17de0644d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7731eb17de0644d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7731eb17de0644d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7731eb17de0644d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7731eb17de0644d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7731eb17de0644d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7731eb17de0644d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7731eb17de0644d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7731eb17de0644d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7731eb17de0644d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7731eb17de0644d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7731eb17de0644d1)]
    fn reference_7731eb17de0644d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7731eb17de0644d1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fddeb4ebf091fe89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FDDEB4EBF091FE89,
        GROUP_NAME,
        "count_python_s_latest_fddeb4ebf091fe89"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fddeb4ebf091fe89)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fddeb4ebf091fe89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fddeb4ebf091fe89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fddeb4ebf091fe89)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fddeb4ebf091fe89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fddeb4ebf091fe89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fddeb4ebf091fe89)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fddeb4ebf091fe89)]
    #[bench::space_run(args = (8usize), setup = setup_native_fddeb4ebf091fe89)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fddeb4ebf091fe89)]
    #[bench::alternating(args = (10usize), setup = setup_native_fddeb4ebf091fe89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fddeb4ebf091fe89)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fddeb4ebf091fe89)]
    fn native_fddeb4ebf091fe89(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fddeb4ebf091fe89"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fddeb4ebf091fe89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FDDEB4EBF091FE89,
        GROUP_NAME,
        "count_rust_s_latest_fddeb4ebf091fe89"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fddeb4ebf091fe89)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fddeb4ebf091fe89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fddeb4ebf091fe89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fddeb4ebf091fe89)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fddeb4ebf091fe89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fddeb4ebf091fe89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fddeb4ebf091fe89)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fddeb4ebf091fe89)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fddeb4ebf091fe89)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fddeb4ebf091fe89)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fddeb4ebf091fe89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fddeb4ebf091fe89)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fddeb4ebf091fe89)]
    fn rust_fddeb4ebf091fe89(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fddeb4ebf091fe89"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fddeb4ebf091fe89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FDDEB4EBF091FE89,
        GROUP_NAME,
        "count_rust_s_latest_fddeb4ebf091fe89"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fddeb4ebf091fe89)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fddeb4ebf091fe89)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fddeb4ebf091fe89)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fddeb4ebf091fe89)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fddeb4ebf091fe89)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fddeb4ebf091fe89)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fddeb4ebf091fe89)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fddeb4ebf091fe89)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fddeb4ebf091fe89)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fddeb4ebf091fe89)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fddeb4ebf091fe89)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fddeb4ebf091fe89)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fddeb4ebf091fe89)]
    fn reference_fddeb4ebf091fe89(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fddeb4ebf091fe89"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7bd4859c4599634a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7BD4859C4599634A,
        GROUP_NAME,
        "count_python_intent_s_bcallback_b_7bd4859c4599634a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7bd4859c4599634a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7bd4859c4599634a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7bd4859c4599634a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7bd4859c4599634a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7bd4859c4599634a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7bd4859c4599634a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7bd4859c4599634a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7bd4859c4599634a)]
    #[bench::space_run(args = (8usize), setup = setup_native_7bd4859c4599634a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7bd4859c4599634a)]
    #[bench::alternating(args = (10usize), setup = setup_native_7bd4859c4599634a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7bd4859c4599634a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7bd4859c4599634a)]
    fn native_7bd4859c4599634a(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7bd4859c4599634a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7bd4859c4599634a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7BD4859C4599634A,
        GROUP_NAME,
        "count_rust_intent_s_bcallback_b_7bd4859c4599634a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7bd4859c4599634a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7bd4859c4599634a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7bd4859c4599634a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7bd4859c4599634a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7bd4859c4599634a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7bd4859c4599634a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7bd4859c4599634a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7bd4859c4599634a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7bd4859c4599634a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7bd4859c4599634a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7bd4859c4599634a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7bd4859c4599634a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7bd4859c4599634a)]
    fn rust_7bd4859c4599634a(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7bd4859c4599634a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7bd4859c4599634a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7BD4859C4599634A,
        GROUP_NAME,
        "count_rust_intent_s_bcallback_b_7bd4859c4599634a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7bd4859c4599634a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7bd4859c4599634a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7bd4859c4599634a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7bd4859c4599634a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7bd4859c4599634a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7bd4859c4599634a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7bd4859c4599634a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7bd4859c4599634a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7bd4859c4599634a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7bd4859c4599634a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7bd4859c4599634a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7bd4859c4599634a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7bd4859c4599634a)]
    fn reference_7bd4859c4599634a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7bd4859c4599634a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c1c50a155457273f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C1C50A155457273F,
        GROUP_NAME,
        "count_python_s_s_c1c50a155457273f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c1c50a155457273f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c1c50a155457273f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c1c50a155457273f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c1c50a155457273f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c1c50a155457273f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c1c50a155457273f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c1c50a155457273f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c1c50a155457273f)]
    #[bench::space_run(args = (8usize), setup = setup_native_c1c50a155457273f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c1c50a155457273f)]
    #[bench::alternating(args = (10usize), setup = setup_native_c1c50a155457273f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c1c50a155457273f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c1c50a155457273f)]
    fn native_c1c50a155457273f(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c1c50a155457273f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c1c50a155457273f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C1C50A155457273F, GROUP_NAME, "count_rust_s_s_c1c50a155457273f")]
    #[bench::empty(args = (0usize), setup = setup_rust_c1c50a155457273f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c1c50a155457273f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c1c50a155457273f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c1c50a155457273f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c1c50a155457273f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c1c50a155457273f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c1c50a155457273f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c1c50a155457273f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c1c50a155457273f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c1c50a155457273f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c1c50a155457273f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c1c50a155457273f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c1c50a155457273f)]
    fn rust_c1c50a155457273f(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c1c50a155457273f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c1c50a155457273f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C1C50A155457273F,
        GROUP_NAME,
        "count_rust_s_s_c1c50a155457273f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c1c50a155457273f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c1c50a155457273f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c1c50a155457273f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c1c50a155457273f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c1c50a155457273f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c1c50a155457273f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c1c50a155457273f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c1c50a155457273f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c1c50a155457273f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c1c50a155457273f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c1c50a155457273f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c1c50a155457273f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c1c50a155457273f)]
    fn reference_c1c50a155457273f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c1c50a155457273f"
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
                criterion::BenchmarkId::new(NATIVE_ACAC3BC9420E6A4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_acac3bc9420e6a4d(regime);
                    bencher.iter(|| native_acac3bc9420e6a4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ACAC3BC9420E6A4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_acac3bc9420e6a4d(regime);
                    bencher.iter(|| rust_acac3bc9420e6a4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ACAC3BC9420E6A4D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_acac3bc9420e6a4d(regime);
                    bencher.iter(|| reference_acac3bc9420e6a4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E835C893EE783D96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e835c893ee783d96(regime);
                    bencher.iter(|| native_e835c893ee783d96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E835C893EE783D96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e835c893ee783d96(regime);
                    bencher.iter(|| rust_e835c893ee783d96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E835C893EE783D96.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e835c893ee783d96(regime);
                    bencher.iter(|| reference_e835c893ee783d96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B51EBC725601E4A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b51ebc725601e4a1(regime);
                    bencher.iter(|| native_b51ebc725601e4a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B51EBC725601E4A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b51ebc725601e4a1(regime);
                    bencher.iter(|| rust_b51ebc725601e4a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B51EBC725601E4A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b51ebc725601e4a1(regime);
                    bencher.iter(|| reference_b51ebc725601e4a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7731EB17DE0644D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7731eb17de0644d1(regime);
                    bencher.iter(|| native_7731eb17de0644d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7731EB17DE0644D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7731eb17de0644d1(regime);
                    bencher.iter(|| rust_7731eb17de0644d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7731EB17DE0644D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7731eb17de0644d1(regime);
                    bencher.iter(|| reference_7731eb17de0644d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FDDEB4EBF091FE89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fddeb4ebf091fe89(regime);
                    bencher.iter(|| native_fddeb4ebf091fe89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FDDEB4EBF091FE89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fddeb4ebf091fe89(regime);
                    bencher.iter(|| rust_fddeb4ebf091fe89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FDDEB4EBF091FE89.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fddeb4ebf091fe89(regime);
                    bencher.iter(|| reference_fddeb4ebf091fe89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7BD4859C4599634A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7bd4859c4599634a(regime);
                    bencher.iter(|| native_7bd4859c4599634a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7BD4859C4599634A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7bd4859c4599634a(regime);
                    bencher.iter(|| rust_7bd4859c4599634a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7BD4859C4599634A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7bd4859c4599634a(regime);
                    bencher.iter(|| reference_7bd4859c4599634a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C1C50A155457273F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c1c50a155457273f(regime);
                    bencher.iter(|| native_c1c50a155457273f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C1C50A155457273F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c1c50a155457273f(regime);
                    bencher.iter(|| rust_c1c50a155457273f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C1C50A155457273F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c1c50a155457273f(regime);
                    bencher.iter(|| reference_c1c50a155457273f(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_ACAC3BC9420E6A4D , RUST_ACAC3BC9420E6A4D , REFERENCE_ACAC3BC9420E6A4D , NATIVE_E835C893EE783D96 , RUST_E835C893EE783D96 , REFERENCE_E835C893EE783D96 , NATIVE_B51EBC725601E4A1 , RUST_B51EBC725601E4A1 , REFERENCE_B51EBC725601E4A1 , NATIVE_7731EB17DE0644D1 , RUST_7731EB17DE0644D1 , REFERENCE_7731EB17DE0644D1 , NATIVE_FDDEB4EBF091FE89 , RUST_FDDEB4EBF091FE89 , REFERENCE_FDDEB4EBF091FE89 , NATIVE_7BD4859C4599634A , RUST_7BD4859C4599634A , REFERENCE_7BD4859C4599634A , NATIVE_C1C50A155457273F , RUST_C1C50A155457273F , REFERENCE_C1C50A155457273F] , } , } ,);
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
