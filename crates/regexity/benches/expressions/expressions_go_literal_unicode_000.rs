//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_literal_unicode_000";
regexity::regex!(Native0, "生日快乐", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "生日快乐", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "生快", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "生快", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
static ENTRIES: [support::Entry; 2usize] = [
    support::Entry {
        local: 0usize,
        index: 16010usize,
        id: "180db44271f8ab45",
        pattern: "生日快乐",
        engine: "Go regexp (RE2)",
        url: "https://github.com/runzhliu/welink/blob/0f282bb5e8468d0826ce386bcdae7d55ad0a74a1/backend/service/contact_service.go#L4992",
        dialect: "go",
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
        index: 16013usize,
        id: "7542485e80f57c6c",
        pattern: "生快",
        engine: "Go regexp (RE2)",
        url: "https://github.com/runzhliu/welink/blob/0f282bb5e8468d0826ce386bcdae7d55ad0a74a1/backend/service/contact_service.go#L4995",
        dialect: "go",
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
    fn setup_rust_180db44271f8ab45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_180DB44271F8AB45,
        GROUP_NAME,
        "count_rust_pattern_180db44271f8ab45"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_180db44271f8ab45)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_180db44271f8ab45)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_180db44271f8ab45)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_180db44271f8ab45)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_180db44271f8ab45)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_180db44271f8ab45)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_180db44271f8ab45)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_180db44271f8ab45)]
    #[bench::space_run(args = (8usize), setup = setup_rust_180db44271f8ab45)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_180db44271f8ab45)]
    #[bench::alternating(args = (10usize), setup = setup_rust_180db44271f8ab45)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_180db44271f8ab45)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_180db44271f8ab45)]
    fn rust_180db44271f8ab45(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_180db44271f8ab45"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_180db44271f8ab45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_180DB44271F8AB45,
        GROUP_NAME,
        "count_rust_pattern_180db44271f8ab45"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_180db44271f8ab45)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_180db44271f8ab45)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_180db44271f8ab45)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_180db44271f8ab45)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_180db44271f8ab45)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_180db44271f8ab45)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_180db44271f8ab45)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_180db44271f8ab45)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_180db44271f8ab45)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_180db44271f8ab45)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_180db44271f8ab45)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_180db44271f8ab45)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_180db44271f8ab45)]
    fn reference_180db44271f8ab45(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_180db44271f8ab45"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7542485e80f57c6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7542485E80F57C6C,
        GROUP_NAME,
        "count_rust_pattern_7542485e80f57c6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7542485e80f57c6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7542485e80f57c6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7542485e80f57c6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7542485e80f57c6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7542485e80f57c6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7542485e80f57c6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7542485e80f57c6c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7542485e80f57c6c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7542485e80f57c6c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7542485e80f57c6c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7542485e80f57c6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7542485e80f57c6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7542485e80f57c6c)]
    fn rust_7542485e80f57c6c(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7542485e80f57c6c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7542485e80f57c6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7542485E80F57C6C,
        GROUP_NAME,
        "count_rust_pattern_7542485e80f57c6c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7542485e80f57c6c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7542485e80f57c6c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7542485e80f57c6c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7542485e80f57c6c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7542485e80f57c6c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7542485e80f57c6c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7542485e80f57c6c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7542485e80f57c6c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7542485e80f57c6c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7542485e80f57c6c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7542485e80f57c6c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7542485e80f57c6c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7542485e80f57c6c)]
    fn reference_7542485e80f57c6c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7542485e80f57c6c"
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
                criterion::BenchmarkId::new(RUST_180DB44271F8AB45.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_180db44271f8ab45(regime);
                    bencher.iter(|| rust_180db44271f8ab45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_180DB44271F8AB45.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_180db44271f8ab45(regime);
                    bencher.iter(|| reference_180db44271f8ab45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7542485E80F57C6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7542485e80f57c6c(regime);
                    bencher.iter(|| rust_7542485e80f57c6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7542485E80F57C6C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7542485e80f57c6c(regime);
                    bencher.iter(|| reference_7542485e80f57c6c(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_180DB44271F8AB45 , REFERENCE_180DB44271F8AB45 , RUST_7542485E80F57C6C , REFERENCE_7542485E80F57C6C] , } , } ,);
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
