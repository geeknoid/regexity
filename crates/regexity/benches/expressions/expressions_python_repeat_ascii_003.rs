//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_repeat_ascii_003";
regexity::regex!(Native0, "[a-z]{2}", dialect = Python);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "[a-z]{2}", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "[0-9a-z]{32}", dialect = Python);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "[0-9a-z]{32}", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(?:[\\ \\t]*)", dialect = Python);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(?:[\\ \\t]*)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
static ENTRIES: [support::Entry; 3usize] = [
    support::Entry {
        local: 0usize,
        index: 6205usize,
        id: "ad707899adf9385f",
        pattern: "[a-z]{2}",
        engine: "Python re",
        url: "https://github.com/django/django/blob/0b40210e4808937a7c0922e8b7502bff4752faa3/django/core/management/commands/makemessages.py#L400",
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
    },
    support::Entry {
        local: 1usize,
        index: 15052usize,
        id: "ff54ea7fdac13508",
        pattern: "[0-9a-z]{32}",
        engine: "Python re",
        url: "https://github.com/HG-ha/ICP_Query/blob/c68e427b34c6cdfa40de29b0ba1dcf973cd2e1ca/src/python/ymicp.py#L309",
        dialect: "python",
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
    support::Entry {
        local: 2usize,
        index: 937usize,
        id: "4a0db6b04ea3a003",
        pattern: "(?:[\\ \\t]*)",
        engine: "Python re",
        url: "https://github.com/yt-dlp/yt-dlp/blob/66f49765d5a46c7be1c2c414f245c71530c4a2fd/devscripts/tomlparse.py#L24",
        dialect: "python",
        native: Some(native_count_2),
        rust: Some(rust_count_2),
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
    fn setup_rust_ad707899adf9385f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AD707899ADF9385F, GROUP_NAME, "count_rust_a_z_2_ad707899adf9385f")]
    #[bench::empty(args = (0usize), setup = setup_rust_ad707899adf9385f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad707899adf9385f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad707899adf9385f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad707899adf9385f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad707899adf9385f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad707899adf9385f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad707899adf9385f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad707899adf9385f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad707899adf9385f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad707899adf9385f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad707899adf9385f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad707899adf9385f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad707899adf9385f)]
    fn rust_ad707899adf9385f(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad707899adf9385f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad707899adf9385f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD707899ADF9385F,
        GROUP_NAME,
        "count_rust_a_z_2_ad707899adf9385f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad707899adf9385f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad707899adf9385f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad707899adf9385f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad707899adf9385f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad707899adf9385f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad707899adf9385f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad707899adf9385f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad707899adf9385f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad707899adf9385f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad707899adf9385f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad707899adf9385f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad707899adf9385f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad707899adf9385f)]
    fn reference_ad707899adf9385f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad707899adf9385f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ff54ea7fdac13508(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FF54EA7FDAC13508,
        GROUP_NAME,
        "count_rust_0_9a_z_32_ff54ea7fdac13508"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ff54ea7fdac13508)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ff54ea7fdac13508)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ff54ea7fdac13508)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ff54ea7fdac13508)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ff54ea7fdac13508)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ff54ea7fdac13508)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ff54ea7fdac13508)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ff54ea7fdac13508)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ff54ea7fdac13508)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ff54ea7fdac13508)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ff54ea7fdac13508)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ff54ea7fdac13508)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ff54ea7fdac13508)]
    fn rust_ff54ea7fdac13508(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ff54ea7fdac13508"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff54ea7fdac13508(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF54EA7FDAC13508,
        GROUP_NAME,
        "count_rust_0_9a_z_32_ff54ea7fdac13508"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff54ea7fdac13508)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff54ea7fdac13508)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff54ea7fdac13508)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff54ea7fdac13508)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff54ea7fdac13508)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff54ea7fdac13508)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff54ea7fdac13508)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff54ea7fdac13508)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff54ea7fdac13508)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff54ea7fdac13508)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff54ea7fdac13508)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff54ea7fdac13508)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff54ea7fdac13508)]
    fn reference_ff54ea7fdac13508(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff54ea7fdac13508"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a0db6b04ea3a003(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4A0DB6B04EA3A003, GROUP_NAME, "count_rust_t_4a0db6b04ea3a003")]
    #[bench::empty(args = (0usize), setup = setup_rust_4a0db6b04ea3a003)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a0db6b04ea3a003)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a0db6b04ea3a003)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a0db6b04ea3a003)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a0db6b04ea3a003)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a0db6b04ea3a003)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a0db6b04ea3a003)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a0db6b04ea3a003)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a0db6b04ea3a003)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a0db6b04ea3a003)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a0db6b04ea3a003)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a0db6b04ea3a003)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a0db6b04ea3a003)]
    fn rust_4a0db6b04ea3a003(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a0db6b04ea3a003"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a0db6b04ea3a003(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A0DB6B04EA3A003,
        GROUP_NAME,
        "count_rust_t_4a0db6b04ea3a003"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a0db6b04ea3a003)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a0db6b04ea3a003)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a0db6b04ea3a003)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a0db6b04ea3a003)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a0db6b04ea3a003)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a0db6b04ea3a003)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a0db6b04ea3a003)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a0db6b04ea3a003)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a0db6b04ea3a003)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a0db6b04ea3a003)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a0db6b04ea3a003)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a0db6b04ea3a003)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a0db6b04ea3a003)]
    fn reference_4a0db6b04ea3a003(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a0db6b04ea3a003"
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
                criterion::BenchmarkId::new(RUST_AD707899ADF9385F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad707899adf9385f(regime);
                    bencher.iter(|| rust_ad707899adf9385f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD707899ADF9385F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad707899adf9385f(regime);
                    bencher.iter(|| reference_ad707899adf9385f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FF54EA7FDAC13508.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ff54ea7fdac13508(regime);
                    bencher.iter(|| rust_ff54ea7fdac13508(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF54EA7FDAC13508.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff54ea7fdac13508(regime);
                    bencher.iter(|| reference_ff54ea7fdac13508(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A0DB6B04EA3A003.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a0db6b04ea3a003(regime);
                    bencher.iter(|| rust_4a0db6b04ea3a003(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A0DB6B04EA3A003.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a0db6b04ea3a003(regime);
                    bencher.iter(|| reference_4a0db6b04ea3a003(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_AD707899ADF9385F , REFERENCE_AD707899ADF9385F , RUST_FF54EA7FDAC13508 , REFERENCE_FF54EA7FDAC13508 , RUST_4A0DB6B04EA3A003 , REFERENCE_4A0DB6B04EA3A003] , } , } ,);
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
