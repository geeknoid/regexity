//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_ascii_anchored_003";
regexity::regex!(Native0, "\\n\\r?[\\t ]*$", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\n\\r?[\\t ]*$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
static ENTRIES: [support::Entry; 1usize] = [support::Entry {
    local: 0usize,
    index: 8088usize,
    id: "5f58dfca6f7d72ca",
    pattern: "\\n\\r?[\\t ]*$",
    engine: "Python re",
    url: "https://github.com/numpy/numpy/blob/4a0e6cb8e6ebd2363c51fceb5266f4023878f719/numpy/_build_utils/tempita/_tempita.py#L632",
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
    fn setup_native_5f58dfca6f7d72ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5F58DFCA6F7D72CA,
        GROUP_NAME,
        "count_python_n_r_t_5f58dfca6f7d72ca"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5f58dfca6f7d72ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5f58dfca6f7d72ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5f58dfca6f7d72ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5f58dfca6f7d72ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5f58dfca6f7d72ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5f58dfca6f7d72ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5f58dfca6f7d72ca)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5f58dfca6f7d72ca)]
    #[bench::space_run(args = (8usize), setup = setup_native_5f58dfca6f7d72ca)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5f58dfca6f7d72ca)]
    #[bench::alternating(args = (10usize), setup = setup_native_5f58dfca6f7d72ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5f58dfca6f7d72ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5f58dfca6f7d72ca)]
    fn native_5f58dfca6f7d72ca(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5f58dfca6f7d72ca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f58dfca6f7d72ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5F58DFCA6F7D72CA, GROUP_NAME, "count_rust_n_r_t_5f58dfca6f7d72ca")]
    #[bench::empty(args = (0usize), setup = setup_rust_5f58dfca6f7d72ca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f58dfca6f7d72ca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f58dfca6f7d72ca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f58dfca6f7d72ca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f58dfca6f7d72ca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f58dfca6f7d72ca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f58dfca6f7d72ca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f58dfca6f7d72ca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f58dfca6f7d72ca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f58dfca6f7d72ca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f58dfca6f7d72ca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f58dfca6f7d72ca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f58dfca6f7d72ca)]
    fn rust_5f58dfca6f7d72ca(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f58dfca6f7d72ca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f58dfca6f7d72ca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F58DFCA6F7D72CA,
        GROUP_NAME,
        "count_rust_n_r_t_5f58dfca6f7d72ca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f58dfca6f7d72ca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f58dfca6f7d72ca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f58dfca6f7d72ca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f58dfca6f7d72ca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f58dfca6f7d72ca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f58dfca6f7d72ca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f58dfca6f7d72ca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f58dfca6f7d72ca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f58dfca6f7d72ca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f58dfca6f7d72ca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f58dfca6f7d72ca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f58dfca6f7d72ca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f58dfca6f7d72ca)]
    fn reference_5f58dfca6f7d72ca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f58dfca6f7d72ca"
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
                criterion::BenchmarkId::new(NATIVE_5F58DFCA6F7D72CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5f58dfca6f7d72ca(regime);
                    bencher.iter(|| native_5f58dfca6f7d72ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F58DFCA6F7D72CA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f58dfca6f7d72ca(regime);
                    bencher.iter(|| rust_5f58dfca6f7d72ca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F58DFCA6F7D72CA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f58dfca6f7d72ca(regime);
                    bencher.iter(|| reference_5f58dfca6f7d72ca(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_5F58DFCA6F7D72CA , RUST_5F58DFCA6F7D72CA , REFERENCE_5F58DFCA6F7D72CA] , } , } ,);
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
