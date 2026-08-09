//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_conditional_000";
regexity::regex!(Native0, "&#(x)?0*(?(1)27|39);?", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "^(\\()?(.*?)(?(1)\\))(?:::.+)?$", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
static ENTRIES: [support::Entry; 2usize] = [
    support::Entry {
        local: 0usize,
        index: 422usize,
        id: "c9024e5655e765cf",
        pattern: "&#(x)?0*(?(1)27|39);?",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
        dialect: "pcre",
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
            "regex parse error:\n    &#(x)?0*(?(1)27|39);?\n              ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 9882usize,
        id: "a1cfdc8cf7103936",
        pattern: "^(\\()?(.*?)(?(1)\\))(?:::.+)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/db/pgsql/Schema.php",
        dialect: "pcre",
        native: Some(native_count_1),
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
            "regex parse error:\n    ^(\\()?(.*?)(?(1)\\))(?:::.+)?$\n                 ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_c9024e5655e765cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C9024E5655E765CF,
        GROUP_NAME,
        "count_pcre_x_0_1_27_c9024e5655e765cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c9024e5655e765cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c9024e5655e765cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c9024e5655e765cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c9024e5655e765cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c9024e5655e765cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c9024e5655e765cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c9024e5655e765cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c9024e5655e765cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_c9024e5655e765cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c9024e5655e765cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_c9024e5655e765cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c9024e5655e765cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c9024e5655e765cf)]
    fn native_c9024e5655e765cf(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c9024e5655e765cf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a1cfdc8cf7103936(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_A1CFDC8CF7103936, GROUP_NAME, "count_pcre_1_a1cfdc8cf7103936")]
    #[bench::empty(args = (0usize), setup = setup_native_a1cfdc8cf7103936)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a1cfdc8cf7103936)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a1cfdc8cf7103936)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a1cfdc8cf7103936)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a1cfdc8cf7103936)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a1cfdc8cf7103936)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a1cfdc8cf7103936)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a1cfdc8cf7103936)]
    #[bench::space_run(args = (8usize), setup = setup_native_a1cfdc8cf7103936)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a1cfdc8cf7103936)]
    #[bench::alternating(args = (10usize), setup = setup_native_a1cfdc8cf7103936)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a1cfdc8cf7103936)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a1cfdc8cf7103936)]
    fn native_a1cfdc8cf7103936(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a1cfdc8cf7103936"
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
                criterion::BenchmarkId::new(NATIVE_C9024E5655E765CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c9024e5655e765cf(regime);
                    bencher.iter(|| native_c9024e5655e765cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A1CFDC8CF7103936.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a1cfdc8cf7103936(regime);
                    bencher.iter(|| native_a1cfdc8cf7103936(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_C9024E5655E765CF , NATIVE_A1CFDC8CF7103936] , } , } ,);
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
