//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_atomic_000";
regexity::regex!(
    Native0,
    "^[A-Za-z0-9!\"#$%&'()*+,\\-./:;<=>?@[\\]^_`{|}~ ]+$",
    dialect = Go
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
static ENTRIES: [support::Entry; 1usize] = [support::Entry {
    local: 0usize,
    index: 16212usize,
    id: "6d766608dc6e93ce",
    pattern: "^[A-Za-z0-9!\"#$%&'()*+,\\-./:;<=>?@[\\]^_`{|}~ ]+$",
    engine: "Go regexp (RE2)",
    url: "https://github.com/dogeum-network/go-dogeum/blob/2b95d591630920d3fd2ffe3d339567fca3544038/signer/core/validation.go#L24",
    dialect: "go",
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
        "regex parse error:\n    ^[A-Za-z0-9!\"#$%&'()*+,\\-./:;<=>?@[\\]^_`{|}~ ]+$\n     ^\nerror: unclosed character class",
    ),
    inputs: OnceLock::new(),
    reference: OnceLock::new(),
}];
mod measurements {
    use super::*;
    fn setup_native_6d766608dc6e93ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6D766608DC6E93CE,
        GROUP_NAME,
        "count_go_a_za_z0_9_6d766608dc6e93ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6d766608dc6e93ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6d766608dc6e93ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6d766608dc6e93ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6d766608dc6e93ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6d766608dc6e93ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6d766608dc6e93ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6d766608dc6e93ce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6d766608dc6e93ce)]
    #[bench::space_run(args = (8usize), setup = setup_native_6d766608dc6e93ce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6d766608dc6e93ce)]
    #[bench::alternating(args = (10usize), setup = setup_native_6d766608dc6e93ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6d766608dc6e93ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6d766608dc6e93ce)]
    fn native_6d766608dc6e93ce(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6d766608dc6e93ce"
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
                criterion::BenchmarkId::new(NATIVE_6D766608DC6E93CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6d766608dc6e93ce(regime);
                    bencher.iter(|| native_6d766608dc6e93ce(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_6D766608DC6E93CE] , } , } ,);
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
