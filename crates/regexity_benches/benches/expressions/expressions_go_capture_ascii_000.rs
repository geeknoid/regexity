//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_capture_ascii_000";
regexity::regex!(Native0, "\\\"(lineNos)\\\":null", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\\"(lineNos)\\\":null", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
static ENTRIES: [support::Entry; 1usize] = [support::Entry {
    local: 0usize,
    index: 6232usize,
    id: "ae2baa82b0c39f0d",
    pattern: "\\\"(lineNos)\\\":null",
    engine: "Go regexp (RE2)",
    url: "https://github.com/gohugoio/hugo/blob/a25af7facfc9de3f17bcd82a9268ded595f0adb4/parser/lowercase_camel_json.go",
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
}];
mod measurements {
    use super::*;
    fn setup_rust_ae2baa82b0c39f0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE2BAA82B0C39F0D,
        GROUP_NAME,
        "count_rust_linenos_null_ae2baa82b0c39f0d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae2baa82b0c39f0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae2baa82b0c39f0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae2baa82b0c39f0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae2baa82b0c39f0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae2baa82b0c39f0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae2baa82b0c39f0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae2baa82b0c39f0d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae2baa82b0c39f0d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae2baa82b0c39f0d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae2baa82b0c39f0d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae2baa82b0c39f0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae2baa82b0c39f0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae2baa82b0c39f0d)]
    fn rust_ae2baa82b0c39f0d(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae2baa82b0c39f0d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae2baa82b0c39f0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE2BAA82B0C39F0D,
        GROUP_NAME,
        "count_rust_linenos_null_ae2baa82b0c39f0d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae2baa82b0c39f0d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae2baa82b0c39f0d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae2baa82b0c39f0d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae2baa82b0c39f0d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae2baa82b0c39f0d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae2baa82b0c39f0d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae2baa82b0c39f0d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae2baa82b0c39f0d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae2baa82b0c39f0d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae2baa82b0c39f0d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae2baa82b0c39f0d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae2baa82b0c39f0d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae2baa82b0c39f0d)]
    fn reference_ae2baa82b0c39f0d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae2baa82b0c39f0d"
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
                criterion::BenchmarkId::new(RUST_AE2BAA82B0C39F0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae2baa82b0c39f0d(regime);
                    bencher.iter(|| rust_ae2baa82b0c39f0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE2BAA82B0C39F0D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae2baa82b0c39f0d(regime);
                    bencher.iter(|| reference_ae2baa82b0c39f0d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_AE2BAA82B0C39F0D , REFERENCE_AE2BAA82B0C39F0D] , } , } ,);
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
