//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_capture_ascii_000";
regexity::regex!(Native0, "(trim\\(name\\) )\\|", dialect = Rust);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
static ENTRIES: [support::Entry; 1usize] = [support::Entry {
    local: 0usize,
    index: 3220usize,
    id: "fec8accfecb9c614",
    pattern: "(trim\\(name\\) )\\|",
    engine: "Rust regex",
    url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/cmd/help.rs#L660",
    dialect: "rust",
    native: Some(native_count_0),
    rust: Some(native_count_0),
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
    fn setup_native_fec8accfecb9c614(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FEC8ACCFECB9C614,
        GROUP_NAME,
        "count_rust_trim_name_fec8accfecb9c614"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fec8accfecb9c614)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fec8accfecb9c614)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fec8accfecb9c614)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fec8accfecb9c614)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fec8accfecb9c614)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fec8accfecb9c614)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fec8accfecb9c614)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fec8accfecb9c614)]
    #[bench::space_run(args = (8usize), setup = setup_native_fec8accfecb9c614)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fec8accfecb9c614)]
    #[bench::alternating(args = (10usize), setup = setup_native_fec8accfecb9c614)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fec8accfecb9c614)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fec8accfecb9c614)]
    fn native_fec8accfecb9c614(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fec8accfecb9c614"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fec8accfecb9c614(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FEC8ACCFECB9C614,
        GROUP_NAME,
        "count_rust_trim_name_fec8accfecb9c614"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fec8accfecb9c614)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fec8accfecb9c614)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fec8accfecb9c614)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fec8accfecb9c614)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fec8accfecb9c614)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fec8accfecb9c614)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fec8accfecb9c614)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fec8accfecb9c614)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fec8accfecb9c614)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fec8accfecb9c614)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fec8accfecb9c614)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fec8accfecb9c614)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fec8accfecb9c614)]
    fn reference_fec8accfecb9c614(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fec8accfecb9c614"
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
                criterion::BenchmarkId::new(NATIVE_FEC8ACCFECB9C614.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fec8accfecb9c614(regime);
                    bencher.iter(|| native_fec8accfecb9c614(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FEC8ACCFECB9C614.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fec8accfecb9c614(regime);
                    bencher.iter(|| reference_fec8accfecb9c614(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_FEC8ACCFECB9C614 , REFERENCE_FEC8ACCFECB9C614] , } , } ,);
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
