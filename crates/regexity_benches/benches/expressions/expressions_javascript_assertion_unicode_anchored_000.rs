//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_assertion_unicode_anchored_000";
regexity::regex!(Native0, "^\\uFEFF", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^\\uFEFF", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^≤", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^≤", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^│\\n", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^│\\n", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
static ENTRIES: [support::Entry; 3usize] = [
    support::Entry {
        local: 0usize,
        index: 12293usize,
        id: "94e60e7e7e210977",
        pattern: "^\\uFEFF",
        engine: "ECMAScript RegExp",
        url: "https://github.com/pnpm/pnpm/blob/4e88dd16358a7e8ee0bcefc3b09f8c7be8b9863a/pnpm11/releasing/versioning/src/intents.ts",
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
        index: 12974usize,
        id: "af27e550e71e125c",
        pattern: "^≤",
        engine: "ECMAScript RegExp",
        url: "https://github.com/webpack/webpack/blob/0b5c4e94be1683fc967a331a2648df1fb44cb2a7/tooling/generate-css-data.js",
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
        index: 12975usize,
        id: "ea579d0bfd10b545",
        pattern: "^│\\n",
        engine: "ECMAScript RegExp",
        url: "https://github.com/yarnpkg/berry/blob/57081c05a398f25c92df1dc78752f2053576cec0/packages/yarnpkg-core/sources/treeUtils.ts",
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
];
mod measurements {
    use super::*;
    fn setup_rust_94e60e7e7e210977(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_94E60E7E7E210977, GROUP_NAME, "count_rust_ufeff_94e60e7e7e210977")]
    #[bench::empty(args = (0usize), setup = setup_rust_94e60e7e7e210977)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94e60e7e7e210977)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94e60e7e7e210977)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94e60e7e7e210977)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94e60e7e7e210977)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94e60e7e7e210977)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94e60e7e7e210977)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94e60e7e7e210977)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94e60e7e7e210977)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94e60e7e7e210977)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94e60e7e7e210977)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94e60e7e7e210977)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94e60e7e7e210977)]
    fn rust_94e60e7e7e210977(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94e60e7e7e210977"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94e60e7e7e210977(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94E60E7E7E210977,
        GROUP_NAME,
        "count_rust_ufeff_94e60e7e7e210977"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94e60e7e7e210977)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94e60e7e7e210977)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94e60e7e7e210977)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94e60e7e7e210977)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94e60e7e7e210977)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94e60e7e7e210977)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94e60e7e7e210977)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94e60e7e7e210977)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94e60e7e7e210977)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94e60e7e7e210977)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94e60e7e7e210977)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94e60e7e7e210977)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94e60e7e7e210977)]
    fn reference_94e60e7e7e210977(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94e60e7e7e210977"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_af27e550e71e125c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AF27E550E71E125C,
        GROUP_NAME,
        "count_rust_pattern_af27e550e71e125c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_af27e550e71e125c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_af27e550e71e125c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_af27e550e71e125c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_af27e550e71e125c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_af27e550e71e125c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_af27e550e71e125c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_af27e550e71e125c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_af27e550e71e125c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_af27e550e71e125c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_af27e550e71e125c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_af27e550e71e125c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_af27e550e71e125c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_af27e550e71e125c)]
    fn rust_af27e550e71e125c(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_af27e550e71e125c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_af27e550e71e125c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AF27E550E71E125C,
        GROUP_NAME,
        "count_rust_pattern_af27e550e71e125c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_af27e550e71e125c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_af27e550e71e125c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_af27e550e71e125c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_af27e550e71e125c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_af27e550e71e125c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_af27e550e71e125c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_af27e550e71e125c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_af27e550e71e125c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_af27e550e71e125c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_af27e550e71e125c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_af27e550e71e125c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_af27e550e71e125c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_af27e550e71e125c)]
    fn reference_af27e550e71e125c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_af27e550e71e125c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea579d0bfd10b545(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EA579D0BFD10B545, GROUP_NAME, "count_rust_n_ea579d0bfd10b545")]
    #[bench::empty(args = (0usize), setup = setup_rust_ea579d0bfd10b545)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea579d0bfd10b545)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea579d0bfd10b545)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea579d0bfd10b545)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea579d0bfd10b545)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea579d0bfd10b545)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea579d0bfd10b545)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea579d0bfd10b545)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea579d0bfd10b545)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea579d0bfd10b545)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea579d0bfd10b545)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea579d0bfd10b545)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea579d0bfd10b545)]
    fn rust_ea579d0bfd10b545(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea579d0bfd10b545"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea579d0bfd10b545(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA579D0BFD10B545,
        GROUP_NAME,
        "count_rust_n_ea579d0bfd10b545"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea579d0bfd10b545)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea579d0bfd10b545)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea579d0bfd10b545)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea579d0bfd10b545)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea579d0bfd10b545)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea579d0bfd10b545)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea579d0bfd10b545)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea579d0bfd10b545)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea579d0bfd10b545)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea579d0bfd10b545)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea579d0bfd10b545)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea579d0bfd10b545)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea579d0bfd10b545)]
    fn reference_ea579d0bfd10b545(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea579d0bfd10b545"
        );
        std::hint::black_box(result)
    }
    fn criterion_benchmarks(criterion: &mut criterion::Criterion) {
        let mut group = criterion.benchmark_group(GROUP_NAME);
        group.sample_size(20);
        group.warm_up_time(std::time::Duration::from_millis(500));
        group.measurement_time(std::time::Duration::from_secs(2));
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94E60E7E7E210977.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94e60e7e7e210977(regime);
                    bencher.iter(|| rust_94e60e7e7e210977(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94E60E7E7E210977.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94e60e7e7e210977(regime);
                    bencher.iter(|| reference_94e60e7e7e210977(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AF27E550E71E125C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_af27e550e71e125c(regime);
                    bencher.iter(|| rust_af27e550e71e125c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AF27E550E71E125C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_af27e550e71e125c(regime);
                    bencher.iter(|| reference_af27e550e71e125c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA579D0BFD10B545.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea579d0bfd10b545(regime);
                    bencher.iter(|| rust_ea579d0bfd10b545(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA579D0BFD10B545.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea579d0bfd10b545(regime);
                    bencher.iter(|| reference_ea579d0bfd10b545(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_94E60E7E7E210977 , REFERENCE_94E60E7E7E210977 , RUST_AF27E550E71E125C , REFERENCE_AF27E550E71E125C , RUST_EA579D0BFD10B545 , REFERENCE_EA579D0BFD10B545] , } , } ,);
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
