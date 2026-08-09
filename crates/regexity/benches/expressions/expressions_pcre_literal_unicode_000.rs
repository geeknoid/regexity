//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_literal_unicode_000";
regexity::regex!(
    Native0,
    "\\xED\\xC3\\x02\\xE9\\x98\\x56\\xE5\\x0C",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "\\xED\\xC3\\x02\\xE9\\x98\\x56\\xE5\\x0C",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "✘ Performance_schema should be activated[.]",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "✘ Performance_schema should be activated[.]",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
static ENTRIES: [support::Entry; 2usize] = [
    support::Entry {
        local: 0usize,
        index: 8422usize,
        id: "397f06ca49af4b3b",
        pattern: "\\xED\\xC3\\x02\\xE9\\x98\\x56\\xE5\\x0C",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_pulsesecure.yar",
        dialect: "pcre",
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
        index: 13995usize,
        id: "a9e8f3b629fa6544",
        pattern: "✘ Performance_schema should be activated[.]",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/audit_logs.pl",
        dialect: "pcre",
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
];
mod measurements {
    use super::*;
    fn setup_rust_397f06ca49af4b3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_397F06CA49AF4B3B,
        GROUP_NAME,
        "count_rust_xed_xc3_x02_xe9_397f06ca49af4b3b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_397f06ca49af4b3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_397f06ca49af4b3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_397f06ca49af4b3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_397f06ca49af4b3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_397f06ca49af4b3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_397f06ca49af4b3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_397f06ca49af4b3b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_397f06ca49af4b3b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_397f06ca49af4b3b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_397f06ca49af4b3b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_397f06ca49af4b3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_397f06ca49af4b3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_397f06ca49af4b3b)]
    fn rust_397f06ca49af4b3b(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_397f06ca49af4b3b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_397f06ca49af4b3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_397F06CA49AF4B3B,
        GROUP_NAME,
        "count_rust_xed_xc3_x02_xe9_397f06ca49af4b3b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_397f06ca49af4b3b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_397f06ca49af4b3b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_397f06ca49af4b3b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_397f06ca49af4b3b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_397f06ca49af4b3b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_397f06ca49af4b3b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_397f06ca49af4b3b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_397f06ca49af4b3b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_397f06ca49af4b3b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_397f06ca49af4b3b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_397f06ca49af4b3b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_397f06ca49af4b3b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_397f06ca49af4b3b)]
    fn reference_397f06ca49af4b3b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_397f06ca49af4b3b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a9e8f3b629fa6544(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A9E8F3B629FA6544,
        GROUP_NAME,
        "count_rust_performance_schema_should_be_a9e8f3b629fa6544"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a9e8f3b629fa6544)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a9e8f3b629fa6544)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a9e8f3b629fa6544)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a9e8f3b629fa6544)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a9e8f3b629fa6544)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a9e8f3b629fa6544)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a9e8f3b629fa6544)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a9e8f3b629fa6544)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a9e8f3b629fa6544)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a9e8f3b629fa6544)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a9e8f3b629fa6544)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a9e8f3b629fa6544)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a9e8f3b629fa6544)]
    fn rust_a9e8f3b629fa6544(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a9e8f3b629fa6544"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a9e8f3b629fa6544(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A9E8F3B629FA6544,
        GROUP_NAME,
        "count_rust_performance_schema_should_be_a9e8f3b629fa6544"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a9e8f3b629fa6544)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a9e8f3b629fa6544)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a9e8f3b629fa6544)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a9e8f3b629fa6544)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a9e8f3b629fa6544)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a9e8f3b629fa6544)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a9e8f3b629fa6544)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a9e8f3b629fa6544)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a9e8f3b629fa6544)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a9e8f3b629fa6544)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a9e8f3b629fa6544)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a9e8f3b629fa6544)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a9e8f3b629fa6544)]
    fn reference_a9e8f3b629fa6544(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a9e8f3b629fa6544"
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
                criterion::BenchmarkId::new(RUST_397F06CA49AF4B3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_397f06ca49af4b3b(regime);
                    bencher.iter(|| rust_397f06ca49af4b3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_397F06CA49AF4B3B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_397f06ca49af4b3b(regime);
                    bencher.iter(|| reference_397f06ca49af4b3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A9E8F3B629FA6544.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a9e8f3b629fa6544(regime);
                    bencher.iter(|| rust_a9e8f3b629fa6544(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A9E8F3B629FA6544.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a9e8f3b629fa6544(regime);
                    bencher.iter(|| reference_a9e8f3b629fa6544(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_397F06CA49AF4B3B , REFERENCE_397F06CA49AF4B3B , RUST_A9E8F3B629FA6544 , REFERENCE_A9E8F3B629FA6544] , } , } ,);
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
