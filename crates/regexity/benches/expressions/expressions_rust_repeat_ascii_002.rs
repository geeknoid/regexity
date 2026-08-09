//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_repeat_ascii_002";
regexity::regex!(Native0, "\\.{3,}", dialect = Rust);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "[-]{3,}", dialect = Rust);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "(?u) {2}", dialect = Rust);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
static ENTRIES: [support::Entry; 3usize] = [
    support::Entry {
        local: 0usize,
        index: 14062usize,
        id: "45bf634b57a9261a",
        pattern: "\\.{3,}",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/php/artisan_cmd.rs#L11",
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
    },
    support::Entry {
        local: 1usize,
        index: 14276usize,
        id: "b39bab5959becb71",
        pattern: "[-]{3,}",
        engine: "Rust regex",
        url: "https://github.com/xberg-io/xberg/blob/3025e8cbb22bd653443428a4ac352489a7f9b831/crates/xberg/src/text/quality.rs#L24",
        dialect: "rust",
        native: Some(native_count_1),
        rust: Some(native_count_1),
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
        local: 2usize,
        index: 1752usize,
        id: "beed42c2805c7dee",
        pattern: "(?u) {2}",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_lint/blob/2dd8ec6b3796d4ae3a455456fa63b22f123e5cab/src/rules/no_regex_spaces.rs#L41",
        dialect: "rust",
        native: Some(native_count_2),
        rust: Some(native_count_2),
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
    fn setup_native_45bf634b57a9261a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_45BF634B57A9261A, GROUP_NAME, "count_rust_3_45bf634b57a9261a")]
    #[bench::empty(args = (0usize), setup = setup_native_45bf634b57a9261a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_45bf634b57a9261a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_45bf634b57a9261a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_45bf634b57a9261a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_45bf634b57a9261a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_45bf634b57a9261a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_45bf634b57a9261a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_45bf634b57a9261a)]
    #[bench::space_run(args = (8usize), setup = setup_native_45bf634b57a9261a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_45bf634b57a9261a)]
    #[bench::alternating(args = (10usize), setup = setup_native_45bf634b57a9261a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_45bf634b57a9261a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_45bf634b57a9261a)]
    fn native_45bf634b57a9261a(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_45bf634b57a9261a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_45bf634b57a9261a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_45BF634B57A9261A,
        GROUP_NAME,
        "count_rust_3_45bf634b57a9261a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_45bf634b57a9261a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_45bf634b57a9261a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_45bf634b57a9261a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_45bf634b57a9261a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_45bf634b57a9261a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_45bf634b57a9261a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_45bf634b57a9261a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_45bf634b57a9261a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_45bf634b57a9261a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_45bf634b57a9261a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_45bf634b57a9261a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_45bf634b57a9261a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_45bf634b57a9261a)]
    fn reference_45bf634b57a9261a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_45bf634b57a9261a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b39bab5959becb71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_B39BAB5959BECB71, GROUP_NAME, "count_rust_3_b39bab5959becb71")]
    #[bench::empty(args = (0usize), setup = setup_native_b39bab5959becb71)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b39bab5959becb71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b39bab5959becb71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b39bab5959becb71)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b39bab5959becb71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b39bab5959becb71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b39bab5959becb71)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b39bab5959becb71)]
    #[bench::space_run(args = (8usize), setup = setup_native_b39bab5959becb71)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b39bab5959becb71)]
    #[bench::alternating(args = (10usize), setup = setup_native_b39bab5959becb71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b39bab5959becb71)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b39bab5959becb71)]
    fn native_b39bab5959becb71(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b39bab5959becb71"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b39bab5959becb71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B39BAB5959BECB71,
        GROUP_NAME,
        "count_rust_3_b39bab5959becb71"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b39bab5959becb71)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b39bab5959becb71)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b39bab5959becb71)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b39bab5959becb71)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b39bab5959becb71)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b39bab5959becb71)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b39bab5959becb71)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b39bab5959becb71)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b39bab5959becb71)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b39bab5959becb71)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b39bab5959becb71)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b39bab5959becb71)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b39bab5959becb71)]
    fn reference_b39bab5959becb71(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b39bab5959becb71"
        );
        std::hint::black_box(result)
    }
    fn setup_native_beed42c2805c7dee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_BEED42C2805C7DEE, GROUP_NAME, "count_rust_u_2_beed42c2805c7dee")]
    #[bench::empty(args = (0usize), setup = setup_native_beed42c2805c7dee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_beed42c2805c7dee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_beed42c2805c7dee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_beed42c2805c7dee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_beed42c2805c7dee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_beed42c2805c7dee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_beed42c2805c7dee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_beed42c2805c7dee)]
    #[bench::space_run(args = (8usize), setup = setup_native_beed42c2805c7dee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_beed42c2805c7dee)]
    #[bench::alternating(args = (10usize), setup = setup_native_beed42c2805c7dee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_beed42c2805c7dee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_beed42c2805c7dee)]
    fn native_beed42c2805c7dee(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_beed42c2805c7dee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_beed42c2805c7dee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BEED42C2805C7DEE,
        GROUP_NAME,
        "count_rust_u_2_beed42c2805c7dee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_beed42c2805c7dee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_beed42c2805c7dee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_beed42c2805c7dee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_beed42c2805c7dee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_beed42c2805c7dee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_beed42c2805c7dee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_beed42c2805c7dee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_beed42c2805c7dee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_beed42c2805c7dee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_beed42c2805c7dee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_beed42c2805c7dee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_beed42c2805c7dee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_beed42c2805c7dee)]
    fn reference_beed42c2805c7dee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_beed42c2805c7dee"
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
                criterion::BenchmarkId::new(NATIVE_45BF634B57A9261A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_45bf634b57a9261a(regime);
                    bencher.iter(|| native_45bf634b57a9261a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_45BF634B57A9261A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_45bf634b57a9261a(regime);
                    bencher.iter(|| reference_45bf634b57a9261a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B39BAB5959BECB71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b39bab5959becb71(regime);
                    bencher.iter(|| native_b39bab5959becb71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B39BAB5959BECB71.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b39bab5959becb71(regime);
                    bencher.iter(|| reference_b39bab5959becb71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BEED42C2805C7DEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_beed42c2805c7dee(regime);
                    bencher.iter(|| native_beed42c2805c7dee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BEED42C2805C7DEE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_beed42c2805c7dee(regime);
                    bencher.iter(|| reference_beed42c2805c7dee(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_45BF634B57A9261A , REFERENCE_45BF634B57A9261A , NATIVE_B39BAB5959BECB71 , REFERENCE_B39BAB5959BECB71 , NATIVE_BEED42C2805C7DEE , REFERENCE_BEED42C2805C7DEE] , } , } ,);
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
