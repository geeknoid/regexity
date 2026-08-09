//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_nested_repeat_unicode_anchored_005";
regexity::regex!(
    Native0,
    "(?:^|\\s)sing-box(?:\\[\\d+\\])?:\\s",
    dialect = Go
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(?:^|\\s)sing-box(?:\\[\\d+\\])?:\\s",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(?:\\s|^|\\(|\\[)(@([0-9]+([\\.,][0-9]+)?(w|d|m|h))+)(?:\\s|$|\\)|\\]|[:;,.?!]\\s|[:;,.?!]$)",
    dialect = Go
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(?:\\s|^|\\(|\\[)(@([0-9]+([\\.,][0-9]+)?(w|d|m|h))+)(?:\\s|$|\\)|\\]|[:;,.?!]\\s|[:;,.?!]$)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
static ENTRIES: [support::Entry; 2usize] = [
    support::Entry {
        local: 0usize,
        index: 16020usize,
        id: "6aa5f6d7104391dc",
        pattern: "(?:^|\\s)sing-box(?:\\[\\d+\\])?:\\s",
        engine: "Go regexp (RE2)",
        url: "https://github.com/SealinGp/sing-box-easy/blob/b49da3c5175b88963a07b8cfc9336599746137f6/app/pkg/service/logs.go#L119",
        dialect: "go",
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
        index: 1015usize,
        id: "bad5c4cb93eb9a57",
        pattern: "(?:\\s|^|\\(|\\[)(@([0-9]+([\\.,][0-9]+)?(w|d|m|h))+)(?:\\s|$|\\)|\\]|[:;,.?!]\\s|[:;,.?!]$)",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/modules/references/references.go",
        dialect: "go",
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
    fn setup_rust_6aa5f6d7104391dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6AA5F6D7104391DC,
        GROUP_NAME,
        "count_rust_s_sing_box_d_6aa5f6d7104391dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6aa5f6d7104391dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6aa5f6d7104391dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6aa5f6d7104391dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6aa5f6d7104391dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6aa5f6d7104391dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6aa5f6d7104391dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6aa5f6d7104391dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6aa5f6d7104391dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6aa5f6d7104391dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6aa5f6d7104391dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6aa5f6d7104391dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6aa5f6d7104391dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6aa5f6d7104391dc)]
    fn rust_6aa5f6d7104391dc(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6aa5f6d7104391dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6aa5f6d7104391dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6AA5F6D7104391DC,
        GROUP_NAME,
        "count_rust_s_sing_box_d_6aa5f6d7104391dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6aa5f6d7104391dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6aa5f6d7104391dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6aa5f6d7104391dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6aa5f6d7104391dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6aa5f6d7104391dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6aa5f6d7104391dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6aa5f6d7104391dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6aa5f6d7104391dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6aa5f6d7104391dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6aa5f6d7104391dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6aa5f6d7104391dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6aa5f6d7104391dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6aa5f6d7104391dc)]
    fn reference_6aa5f6d7104391dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6aa5f6d7104391dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bad5c4cb93eb9a57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BAD5C4CB93EB9A57,
        GROUP_NAME,
        "count_rust_s_0_9_0_bad5c4cb93eb9a57"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bad5c4cb93eb9a57)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bad5c4cb93eb9a57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bad5c4cb93eb9a57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bad5c4cb93eb9a57)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bad5c4cb93eb9a57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bad5c4cb93eb9a57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bad5c4cb93eb9a57)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bad5c4cb93eb9a57)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bad5c4cb93eb9a57)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bad5c4cb93eb9a57)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bad5c4cb93eb9a57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bad5c4cb93eb9a57)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bad5c4cb93eb9a57)]
    fn rust_bad5c4cb93eb9a57(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bad5c4cb93eb9a57"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bad5c4cb93eb9a57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BAD5C4CB93EB9A57,
        GROUP_NAME,
        "count_rust_s_0_9_0_bad5c4cb93eb9a57"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bad5c4cb93eb9a57)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bad5c4cb93eb9a57)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bad5c4cb93eb9a57)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bad5c4cb93eb9a57)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bad5c4cb93eb9a57)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bad5c4cb93eb9a57)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bad5c4cb93eb9a57)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bad5c4cb93eb9a57)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bad5c4cb93eb9a57)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bad5c4cb93eb9a57)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bad5c4cb93eb9a57)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bad5c4cb93eb9a57)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bad5c4cb93eb9a57)]
    fn reference_bad5c4cb93eb9a57(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bad5c4cb93eb9a57"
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
                criterion::BenchmarkId::new(RUST_6AA5F6D7104391DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6aa5f6d7104391dc(regime);
                    bencher.iter(|| rust_6aa5f6d7104391dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6AA5F6D7104391DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6aa5f6d7104391dc(regime);
                    bencher.iter(|| reference_6aa5f6d7104391dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BAD5C4CB93EB9A57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bad5c4cb93eb9a57(regime);
                    bencher.iter(|| rust_bad5c4cb93eb9a57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BAD5C4CB93EB9A57.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bad5c4cb93eb9a57(regime);
                    bencher.iter(|| reference_bad5c4cb93eb9a57(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_6AA5F6D7104391DC , REFERENCE_6AA5F6D7104391DC , RUST_BAD5C4CB93EB9A57 , REFERENCE_BAD5C4CB93EB9A57] , } , } ,);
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
