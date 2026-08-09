//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_assertion_ascii_anchored_001";
regexity::regex!(Native0, "\\.run\\b", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\.run\\b", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\.open\\b", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\.open\\b", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
static ENTRIES: [support::Entry; 2usize] = [
    support::Entry {
        local: 0usize,
        index: 6767usize,
        id: "42fc8e22d317fcda",
        pattern: "\\.run\\b",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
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
        index: 6757usize,
        id: "c6ba685488f6f80d",
        pattern: "\\.open\\b",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
        dialect: "pcre",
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
    fn setup_rust_42fc8e22d317fcda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_42FC8E22D317FCDA, GROUP_NAME, "count_rust_run_b_42fc8e22d317fcda")]
    #[bench::empty(args = (0usize), setup = setup_rust_42fc8e22d317fcda)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_42fc8e22d317fcda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_42fc8e22d317fcda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_42fc8e22d317fcda)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_42fc8e22d317fcda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_42fc8e22d317fcda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_42fc8e22d317fcda)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_42fc8e22d317fcda)]
    #[bench::space_run(args = (8usize), setup = setup_rust_42fc8e22d317fcda)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_42fc8e22d317fcda)]
    #[bench::alternating(args = (10usize), setup = setup_rust_42fc8e22d317fcda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_42fc8e22d317fcda)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_42fc8e22d317fcda)]
    fn rust_42fc8e22d317fcda(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_42fc8e22d317fcda"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_42fc8e22d317fcda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_42FC8E22D317FCDA,
        GROUP_NAME,
        "count_rust_run_b_42fc8e22d317fcda"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_42fc8e22d317fcda)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_42fc8e22d317fcda)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_42fc8e22d317fcda)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_42fc8e22d317fcda)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_42fc8e22d317fcda)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_42fc8e22d317fcda)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_42fc8e22d317fcda)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_42fc8e22d317fcda)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_42fc8e22d317fcda)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_42fc8e22d317fcda)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_42fc8e22d317fcda)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_42fc8e22d317fcda)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_42fc8e22d317fcda)]
    fn reference_42fc8e22d317fcda(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_42fc8e22d317fcda"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c6ba685488f6f80d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C6BA685488F6F80D,
        GROUP_NAME,
        "count_rust_open_b_c6ba685488f6f80d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c6ba685488f6f80d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c6ba685488f6f80d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c6ba685488f6f80d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c6ba685488f6f80d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c6ba685488f6f80d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c6ba685488f6f80d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c6ba685488f6f80d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c6ba685488f6f80d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c6ba685488f6f80d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c6ba685488f6f80d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c6ba685488f6f80d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c6ba685488f6f80d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c6ba685488f6f80d)]
    fn rust_c6ba685488f6f80d(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c6ba685488f6f80d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c6ba685488f6f80d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C6BA685488F6F80D,
        GROUP_NAME,
        "count_rust_open_b_c6ba685488f6f80d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c6ba685488f6f80d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c6ba685488f6f80d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c6ba685488f6f80d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c6ba685488f6f80d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c6ba685488f6f80d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c6ba685488f6f80d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c6ba685488f6f80d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c6ba685488f6f80d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c6ba685488f6f80d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c6ba685488f6f80d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c6ba685488f6f80d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c6ba685488f6f80d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c6ba685488f6f80d)]
    fn reference_c6ba685488f6f80d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c6ba685488f6f80d"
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
                criterion::BenchmarkId::new(RUST_42FC8E22D317FCDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_42fc8e22d317fcda(regime);
                    bencher.iter(|| rust_42fc8e22d317fcda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_42FC8E22D317FCDA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_42fc8e22d317fcda(regime);
                    bencher.iter(|| reference_42fc8e22d317fcda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C6BA685488F6F80D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c6ba685488f6f80d(regime);
                    bencher.iter(|| rust_c6ba685488f6f80d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C6BA685488F6F80D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c6ba685488f6f80d(regime);
                    bencher.iter(|| reference_c6ba685488f6f80d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_42FC8E22D317FCDA , REFERENCE_42FC8E22D317FCDA , RUST_C6BA685488F6F80D , REFERENCE_C6BA685488F6F80D] , } , } ,);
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
