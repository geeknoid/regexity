//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_atomic_000";
regexity::regex!(Native0, "(?m)^<!--(?>(?:.|\\n)*?-->)\\n+", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
static ENTRIES: [support::Entry; 1usize] = [support::Entry {
    local: 0usize,
    index: 1674usize,
    id: "90a724681cd3a1f5",
    pattern: "(?m)^<!--(?>(?:.|\\n)*?-->)\\n+",
    engine: "Python re",
    url: "https://github.com/psf/black/blob/8947c48ef2077c3a301b03c1e814dc2e3f78436e/scripts/release.py#L155",
    dialect: "python",
    native: Some(native_count_0),
    rust: None,
    native_compilation: support::Compilation {
        status: "accepted",
        error: None,
    },
    rust_compilation: support::Compilation {
        status: "not-applicable",
        error: None,
    },
    reference_error: Some(
        "regex parse error:\n    (?m)^<!--(?>(?:.|\\n)*?-->)\\n+\n               ^\nerror: unrecognized flag",
    ),
    inputs: OnceLock::new(),
    reference: OnceLock::new(),
}];
mod measurements {
    use super::*;
    fn setup_native_90a724681cd3a1f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_90A724681CD3A1F5,
        GROUP_NAME,
        "count_python_m_n_n_90a724681cd3a1f5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_90a724681cd3a1f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_90a724681cd3a1f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_90a724681cd3a1f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_90a724681cd3a1f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_90a724681cd3a1f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_90a724681cd3a1f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_90a724681cd3a1f5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_90a724681cd3a1f5)]
    #[bench::space_run(args = (8usize), setup = setup_native_90a724681cd3a1f5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_90a724681cd3a1f5)]
    #[bench::alternating(args = (10usize), setup = setup_native_90a724681cd3a1f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_90a724681cd3a1f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_90a724681cd3a1f5)]
    fn native_90a724681cd3a1f5(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_90a724681cd3a1f5"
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
                criterion::BenchmarkId::new(NATIVE_90A724681CD3A1F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_90a724681cd3a1f5(regime);
                    bencher.iter(|| native_90a724681cd3a1f5(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_90A724681CD3A1F5] , } , } ,);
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
