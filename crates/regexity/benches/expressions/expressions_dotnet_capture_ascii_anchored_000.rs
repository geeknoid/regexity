//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_capture_ascii_anchored_000";
regexity::regex!(Native0, "\\b(2160p), 4K\\b", dialect = DotNet);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\b(2160p), 4K\\b", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
static ENTRIES: [support::Entry; 1usize] = [support::Entry {
    local: 0usize,
    index: 7575usize,
    id: "ee82472a08cc5b6a",
    pattern: "\\b(2160p), 4K\\b",
    engine: ".NET Regex",
    url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/RuTracker.cs",
    dialect: "dotnet",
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
}];
mod measurements {
    use super::*;
    fn setup_native_ee82472a08cc5b6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EE82472A08CC5B6A,
        GROUP_NAME,
        "count_dotnet_b_2160p_4k_b_ee82472a08cc5b6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ee82472a08cc5b6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ee82472a08cc5b6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ee82472a08cc5b6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ee82472a08cc5b6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ee82472a08cc5b6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ee82472a08cc5b6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ee82472a08cc5b6a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ee82472a08cc5b6a)]
    #[bench::space_run(args = (8usize), setup = setup_native_ee82472a08cc5b6a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ee82472a08cc5b6a)]
    #[bench::alternating(args = (10usize), setup = setup_native_ee82472a08cc5b6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ee82472a08cc5b6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ee82472a08cc5b6a)]
    fn native_ee82472a08cc5b6a(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ee82472a08cc5b6a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee82472a08cc5b6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE82472A08CC5B6A,
        GROUP_NAME,
        "count_rust_b_2160p_4k_b_ee82472a08cc5b6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee82472a08cc5b6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee82472a08cc5b6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee82472a08cc5b6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee82472a08cc5b6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee82472a08cc5b6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee82472a08cc5b6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee82472a08cc5b6a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee82472a08cc5b6a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee82472a08cc5b6a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee82472a08cc5b6a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee82472a08cc5b6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee82472a08cc5b6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee82472a08cc5b6a)]
    fn rust_ee82472a08cc5b6a(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee82472a08cc5b6a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee82472a08cc5b6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE82472A08CC5B6A,
        GROUP_NAME,
        "count_rust_b_2160p_4k_b_ee82472a08cc5b6a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee82472a08cc5b6a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee82472a08cc5b6a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee82472a08cc5b6a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee82472a08cc5b6a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee82472a08cc5b6a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee82472a08cc5b6a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee82472a08cc5b6a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee82472a08cc5b6a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee82472a08cc5b6a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee82472a08cc5b6a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee82472a08cc5b6a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee82472a08cc5b6a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee82472a08cc5b6a)]
    fn reference_ee82472a08cc5b6a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee82472a08cc5b6a"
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
                criterion::BenchmarkId::new(NATIVE_EE82472A08CC5B6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ee82472a08cc5b6a(regime);
                    bencher.iter(|| native_ee82472a08cc5b6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE82472A08CC5B6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee82472a08cc5b6a(regime);
                    bencher.iter(|| rust_ee82472a08cc5b6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE82472A08CC5B6A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee82472a08cc5b6a(regime);
                    bencher.iter(|| reference_ee82472a08cc5b6a(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_EE82472A08CC5B6A , RUST_EE82472A08CC5B6A , REFERENCE_EE82472A08CC5B6A] , } , } ,);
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
