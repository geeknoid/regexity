//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_capture_ascii_000";
regexity::regex!(Native0, "\\.(metrics)", dialect = Java);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\.(metrics)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "'(destroy_vm)/", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "'(destroy_vm)/", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
static ENTRIES: [support::Entry; 2usize] = [
    support::Entry {
        local: 0usize,
        index: 6651usize,
        id: "138f96cd4d15a0ed",
        pattern: "\\.(metrics)",
        engine: "Java Pattern",
        url: "https://github.com/apache/kafka/blob/74e37d733b9515823c5100ce30ad1211f25a6b3f/clients/src/main/java/org/apache/kafka/common/telemetry/internals/TelemetryMetricNamingConvention.java",
        dialect: "java",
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
        index: 474usize,
        id: "f92acccde782dc94",
        pattern: "'(destroy_vm)/",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/utils/LogCompilation/src/main/java/com/sun/hotspot/tools/compiler/LogCleanupReader.java",
        dialect: "java",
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
    fn setup_rust_138f96cd4d15a0ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_138F96CD4D15A0ED,
        GROUP_NAME,
        "count_rust_metrics_138f96cd4d15a0ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_138f96cd4d15a0ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_138f96cd4d15a0ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_138f96cd4d15a0ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_138f96cd4d15a0ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_138f96cd4d15a0ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_138f96cd4d15a0ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_138f96cd4d15a0ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_138f96cd4d15a0ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_138f96cd4d15a0ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_138f96cd4d15a0ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_138f96cd4d15a0ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_138f96cd4d15a0ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_138f96cd4d15a0ed)]
    fn rust_138f96cd4d15a0ed(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_138f96cd4d15a0ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_138f96cd4d15a0ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_138F96CD4D15A0ED,
        GROUP_NAME,
        "count_rust_metrics_138f96cd4d15a0ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_138f96cd4d15a0ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_138f96cd4d15a0ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_138f96cd4d15a0ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_138f96cd4d15a0ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_138f96cd4d15a0ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_138f96cd4d15a0ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_138f96cd4d15a0ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_138f96cd4d15a0ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_138f96cd4d15a0ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_138f96cd4d15a0ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_138f96cd4d15a0ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_138f96cd4d15a0ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_138f96cd4d15a0ed)]
    fn reference_138f96cd4d15a0ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_138f96cd4d15a0ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f92acccde782dc94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F92ACCCDE782DC94,
        GROUP_NAME,
        "count_rust_destroy_vm_f92acccde782dc94"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f92acccde782dc94)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f92acccde782dc94)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f92acccde782dc94)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f92acccde782dc94)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f92acccde782dc94)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f92acccde782dc94)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f92acccde782dc94)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f92acccde782dc94)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f92acccde782dc94)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f92acccde782dc94)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f92acccde782dc94)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f92acccde782dc94)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f92acccde782dc94)]
    fn rust_f92acccde782dc94(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f92acccde782dc94"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f92acccde782dc94(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F92ACCCDE782DC94,
        GROUP_NAME,
        "count_rust_destroy_vm_f92acccde782dc94"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f92acccde782dc94)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f92acccde782dc94)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f92acccde782dc94)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f92acccde782dc94)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f92acccde782dc94)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f92acccde782dc94)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f92acccde782dc94)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f92acccde782dc94)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f92acccde782dc94)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f92acccde782dc94)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f92acccde782dc94)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f92acccde782dc94)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f92acccde782dc94)]
    fn reference_f92acccde782dc94(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f92acccde782dc94"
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
                criterion::BenchmarkId::new(RUST_138F96CD4D15A0ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_138f96cd4d15a0ed(regime);
                    bencher.iter(|| rust_138f96cd4d15a0ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_138F96CD4D15A0ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_138f96cd4d15a0ed(regime);
                    bencher.iter(|| reference_138f96cd4d15a0ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F92ACCCDE782DC94.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f92acccde782dc94(regime);
                    bencher.iter(|| rust_f92acccde782dc94(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F92ACCCDE782DC94.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f92acccde782dc94(regime);
                    bencher.iter(|| reference_f92acccde782dc94(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_138F96CD4D15A0ED , REFERENCE_138F96CD4D15A0ED , RUST_F92ACCCDE782DC94 , REFERENCE_F92ACCCDE782DC94] , } , } ,);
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
