//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_capture_ascii_000";
regexity::regex!(Native0, "--(verbose)", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "--(verbose)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
static ENTRIES: [support::Entry; 1usize] = [support::Entry {
    local: 0usize,
    index: 3326usize,
    id: "08701b91045599fc",
    pattern: "--(verbose)",
    engine: "Python re",
    url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/f2py/f2py2e.py#L670",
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
}];
mod measurements {
    use super::*;
    fn setup_rust_08701b91045599fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08701B91045599FC,
        GROUP_NAME,
        "count_rust_verbose_08701b91045599fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08701b91045599fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08701b91045599fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08701b91045599fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08701b91045599fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08701b91045599fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08701b91045599fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08701b91045599fc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08701b91045599fc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08701b91045599fc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08701b91045599fc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08701b91045599fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08701b91045599fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08701b91045599fc)]
    fn rust_08701b91045599fc(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08701b91045599fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08701b91045599fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08701B91045599FC,
        GROUP_NAME,
        "count_rust_verbose_08701b91045599fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08701b91045599fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08701b91045599fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08701b91045599fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08701b91045599fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08701b91045599fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08701b91045599fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08701b91045599fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08701b91045599fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08701b91045599fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08701b91045599fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08701b91045599fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08701b91045599fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08701b91045599fc)]
    fn reference_08701b91045599fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08701b91045599fc"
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
                criterion::BenchmarkId::new(RUST_08701B91045599FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08701b91045599fc(regime);
                    bencher.iter(|| rust_08701b91045599fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08701B91045599FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08701b91045599fc(regime);
                    bencher.iter(|| reference_08701b91045599fc(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_08701B91045599FC , REFERENCE_08701B91045599FC] , } , } ,);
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
