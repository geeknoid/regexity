//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_assertion_ascii_anchored_007";
regexity::regex!(Native0, "\\.git$", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\.git$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\.shp$", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\.shp$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\.dbf$", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\.dbf$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "type\\b", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "type\\b", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "\\.svg\\b", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "\\.svg\\b", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
static ENTRIES: [support::Entry; 5usize] = [
    support::Entry {
        local: 0usize,
        index: 6727usize,
        id: "fa6495e76af00b03",
        pattern: "\\.git$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/npm/cli/blob/d6c612258c571c71a00f496c1f8980ed13b8a4d9/lib/commands/repo.js",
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
        index: 6770usize,
        id: "fa94238e6f998998",
        pattern: "\\.shp$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/tools/geo-picking/shapefile.js",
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
        index: 6723usize,
        id: "fdbb58ff5f90b0fb",
        pattern: "\\.dbf$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/mrdoob/three.js/blob/f4af62eaa39dc368663f7b4fe64a731ae16cf664/manual/resources/tools/geo-picking/shapefile.js",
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
        index: 13830usize,
        id: "69a3fe3f4cbde0d3",
        pattern: "type\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/1-parse/state/tag.js",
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
        index: 6773usize,
        id: "ad06b530500aaa8d",
        pattern: "\\.svg\\b",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/server/middlewares/transform.ts",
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
    fn setup_rust_fa6495e76af00b03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FA6495E76AF00B03, GROUP_NAME, "count_rust_git_fa6495e76af00b03")]
    #[bench::empty(args = (0usize), setup = setup_rust_fa6495e76af00b03)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa6495e76af00b03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa6495e76af00b03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa6495e76af00b03)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa6495e76af00b03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa6495e76af00b03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa6495e76af00b03)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa6495e76af00b03)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa6495e76af00b03)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa6495e76af00b03)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa6495e76af00b03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa6495e76af00b03)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa6495e76af00b03)]
    fn rust_fa6495e76af00b03(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa6495e76af00b03"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa6495e76af00b03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA6495E76AF00B03,
        GROUP_NAME,
        "count_rust_git_fa6495e76af00b03"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa6495e76af00b03)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa6495e76af00b03)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa6495e76af00b03)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa6495e76af00b03)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa6495e76af00b03)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa6495e76af00b03)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa6495e76af00b03)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa6495e76af00b03)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa6495e76af00b03)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa6495e76af00b03)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa6495e76af00b03)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa6495e76af00b03)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa6495e76af00b03)]
    fn reference_fa6495e76af00b03(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa6495e76af00b03"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa94238e6f998998(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FA94238E6F998998, GROUP_NAME, "count_rust_shp_fa94238e6f998998")]
    #[bench::empty(args = (0usize), setup = setup_rust_fa94238e6f998998)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa94238e6f998998)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa94238e6f998998)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa94238e6f998998)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa94238e6f998998)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa94238e6f998998)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa94238e6f998998)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa94238e6f998998)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa94238e6f998998)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa94238e6f998998)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa94238e6f998998)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa94238e6f998998)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa94238e6f998998)]
    fn rust_fa94238e6f998998(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa94238e6f998998"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa94238e6f998998(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA94238E6F998998,
        GROUP_NAME,
        "count_rust_shp_fa94238e6f998998"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa94238e6f998998)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa94238e6f998998)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa94238e6f998998)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa94238e6f998998)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa94238e6f998998)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa94238e6f998998)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa94238e6f998998)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa94238e6f998998)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa94238e6f998998)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa94238e6f998998)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa94238e6f998998)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa94238e6f998998)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa94238e6f998998)]
    fn reference_fa94238e6f998998(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa94238e6f998998"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fdbb58ff5f90b0fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FDBB58FF5F90B0FB, GROUP_NAME, "count_rust_dbf_fdbb58ff5f90b0fb")]
    #[bench::empty(args = (0usize), setup = setup_rust_fdbb58ff5f90b0fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fdbb58ff5f90b0fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fdbb58ff5f90b0fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fdbb58ff5f90b0fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fdbb58ff5f90b0fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fdbb58ff5f90b0fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fdbb58ff5f90b0fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fdbb58ff5f90b0fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fdbb58ff5f90b0fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fdbb58ff5f90b0fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fdbb58ff5f90b0fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fdbb58ff5f90b0fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fdbb58ff5f90b0fb)]
    fn rust_fdbb58ff5f90b0fb(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fdbb58ff5f90b0fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fdbb58ff5f90b0fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FDBB58FF5F90B0FB,
        GROUP_NAME,
        "count_rust_dbf_fdbb58ff5f90b0fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fdbb58ff5f90b0fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fdbb58ff5f90b0fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fdbb58ff5f90b0fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fdbb58ff5f90b0fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fdbb58ff5f90b0fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fdbb58ff5f90b0fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fdbb58ff5f90b0fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fdbb58ff5f90b0fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fdbb58ff5f90b0fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fdbb58ff5f90b0fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fdbb58ff5f90b0fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fdbb58ff5f90b0fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fdbb58ff5f90b0fb)]
    fn reference_fdbb58ff5f90b0fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fdbb58ff5f90b0fb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_69a3fe3f4cbde0d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_69A3FE3F4CBDE0D3,
        GROUP_NAME,
        "count_javascript_type_b_69a3fe3f4cbde0d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_69a3fe3f4cbde0d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_69a3fe3f4cbde0d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_69a3fe3f4cbde0d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_69a3fe3f4cbde0d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_69a3fe3f4cbde0d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_69a3fe3f4cbde0d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_69a3fe3f4cbde0d3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_69a3fe3f4cbde0d3)]
    #[bench::space_run(args = (8usize), setup = setup_native_69a3fe3f4cbde0d3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_69a3fe3f4cbde0d3)]
    #[bench::alternating(args = (10usize), setup = setup_native_69a3fe3f4cbde0d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_69a3fe3f4cbde0d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_69a3fe3f4cbde0d3)]
    fn native_69a3fe3f4cbde0d3(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_69a3fe3f4cbde0d3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_69a3fe3f4cbde0d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_69A3FE3F4CBDE0D3,
        GROUP_NAME,
        "count_rust_type_b_69a3fe3f4cbde0d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_69a3fe3f4cbde0d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_69a3fe3f4cbde0d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_69a3fe3f4cbde0d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_69a3fe3f4cbde0d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_69a3fe3f4cbde0d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_69a3fe3f4cbde0d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_69a3fe3f4cbde0d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_69a3fe3f4cbde0d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_69a3fe3f4cbde0d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_69a3fe3f4cbde0d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_69a3fe3f4cbde0d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_69a3fe3f4cbde0d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_69a3fe3f4cbde0d3)]
    fn rust_69a3fe3f4cbde0d3(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_69a3fe3f4cbde0d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_69a3fe3f4cbde0d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_69A3FE3F4CBDE0D3,
        GROUP_NAME,
        "count_rust_type_b_69a3fe3f4cbde0d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_69a3fe3f4cbde0d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_69a3fe3f4cbde0d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_69a3fe3f4cbde0d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_69a3fe3f4cbde0d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_69a3fe3f4cbde0d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_69a3fe3f4cbde0d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_69a3fe3f4cbde0d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_69a3fe3f4cbde0d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_69a3fe3f4cbde0d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_69a3fe3f4cbde0d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_69a3fe3f4cbde0d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_69a3fe3f4cbde0d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_69a3fe3f4cbde0d3)]
    fn reference_69a3fe3f4cbde0d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_69a3fe3f4cbde0d3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ad06b530500aaa8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AD06B530500AAA8D,
        GROUP_NAME,
        "count_javascript_svg_b_ad06b530500aaa8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ad06b530500aaa8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ad06b530500aaa8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ad06b530500aaa8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ad06b530500aaa8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ad06b530500aaa8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ad06b530500aaa8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ad06b530500aaa8d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ad06b530500aaa8d)]
    #[bench::space_run(args = (8usize), setup = setup_native_ad06b530500aaa8d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ad06b530500aaa8d)]
    #[bench::alternating(args = (10usize), setup = setup_native_ad06b530500aaa8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ad06b530500aaa8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ad06b530500aaa8d)]
    fn native_ad06b530500aaa8d(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ad06b530500aaa8d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad06b530500aaa8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AD06B530500AAA8D, GROUP_NAME, "count_rust_svg_b_ad06b530500aaa8d")]
    #[bench::empty(args = (0usize), setup = setup_rust_ad06b530500aaa8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad06b530500aaa8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad06b530500aaa8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad06b530500aaa8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad06b530500aaa8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad06b530500aaa8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad06b530500aaa8d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad06b530500aaa8d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad06b530500aaa8d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad06b530500aaa8d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad06b530500aaa8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad06b530500aaa8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad06b530500aaa8d)]
    fn rust_ad06b530500aaa8d(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad06b530500aaa8d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad06b530500aaa8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD06B530500AAA8D,
        GROUP_NAME,
        "count_rust_svg_b_ad06b530500aaa8d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad06b530500aaa8d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad06b530500aaa8d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad06b530500aaa8d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad06b530500aaa8d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad06b530500aaa8d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad06b530500aaa8d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad06b530500aaa8d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad06b530500aaa8d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad06b530500aaa8d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad06b530500aaa8d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad06b530500aaa8d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad06b530500aaa8d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad06b530500aaa8d)]
    fn reference_ad06b530500aaa8d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad06b530500aaa8d"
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
                criterion::BenchmarkId::new(RUST_FA6495E76AF00B03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa6495e76af00b03(regime);
                    bencher.iter(|| rust_fa6495e76af00b03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA6495E76AF00B03.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa6495e76af00b03(regime);
                    bencher.iter(|| reference_fa6495e76af00b03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA94238E6F998998.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa94238e6f998998(regime);
                    bencher.iter(|| rust_fa94238e6f998998(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA94238E6F998998.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa94238e6f998998(regime);
                    bencher.iter(|| reference_fa94238e6f998998(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FDBB58FF5F90B0FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fdbb58ff5f90b0fb(regime);
                    bencher.iter(|| rust_fdbb58ff5f90b0fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FDBB58FF5F90B0FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fdbb58ff5f90b0fb(regime);
                    bencher.iter(|| reference_fdbb58ff5f90b0fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_69A3FE3F4CBDE0D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_69a3fe3f4cbde0d3(regime);
                    bencher.iter(|| native_69a3fe3f4cbde0d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_69A3FE3F4CBDE0D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_69a3fe3f4cbde0d3(regime);
                    bencher.iter(|| rust_69a3fe3f4cbde0d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_69A3FE3F4CBDE0D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_69a3fe3f4cbde0d3(regime);
                    bencher.iter(|| reference_69a3fe3f4cbde0d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AD06B530500AAA8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ad06b530500aaa8d(regime);
                    bencher.iter(|| native_ad06b530500aaa8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD06B530500AAA8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad06b530500aaa8d(regime);
                    bencher.iter(|| rust_ad06b530500aaa8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD06B530500AAA8D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad06b530500aaa8d(regime);
                    bencher.iter(|| reference_ad06b530500aaa8d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_FA6495E76AF00B03 , REFERENCE_FA6495E76AF00B03 , RUST_FA94238E6F998998 , REFERENCE_FA94238E6F998998 , RUST_FDBB58FF5F90B0FB , REFERENCE_FDBB58FF5F90B0FB , NATIVE_69A3FE3F4CBDE0D3 , RUST_69A3FE3F4CBDE0D3 , REFERENCE_69A3FE3F4CBDE0D3 , NATIVE_AD06B530500AAA8D , RUST_AD06B530500AAA8D , REFERENCE_AD06B530500AAA8D] , } , } ,);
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
