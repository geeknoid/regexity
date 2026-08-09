//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_assertion_ascii_anchored_002";
regexity::regex!(Native0, "(?m)^", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(?m)^", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\b", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\b", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(?i)\\b", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(?i)\\b", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
static ENTRIES: [support::Entry; 3usize] = [
    support::Entry {
        local: 0usize,
        index: 1653usize,
        id: "f9e6c369391dfa84",
        pattern: "(?m)^",
        engine: "Go regexp (RE2)",
        url: "https://github.com/cli/cli/blob/cc831722b71c3fc1603e6473bd1d9da27c0605e5/pkg/cmd/pr/create/create.go",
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
        index: 15680usize,
        id: "09505e07b5de991b",
        pattern: "\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/JuliusBrussee/caveman/blob/17f9f2ec2377b0bfe16b52ee03a462e7f0a02bc8/rewriter/gate.go#L169",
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
    support::Entry {
        local: 2usize,
        index: 15681usize,
        id: "cb7b29ab035ac0ec",
        pattern: "(?i)\\b",
        engine: "Go regexp (RE2)",
        url: "https://github.com/JuliusBrussee/caveman/blob/17f9f2ec2377b0bfe16b52ee03a462e7f0a02bc8/rewriter/gate.go#L174",
        dialect: "go",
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
    fn setup_rust_f9e6c369391dfa84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F9E6C369391DFA84, GROUP_NAME, "count_rust_m_f9e6c369391dfa84")]
    #[bench::empty(args = (0usize), setup = setup_rust_f9e6c369391dfa84)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9e6c369391dfa84)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9e6c369391dfa84)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9e6c369391dfa84)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9e6c369391dfa84)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9e6c369391dfa84)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9e6c369391dfa84)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9e6c369391dfa84)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9e6c369391dfa84)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9e6c369391dfa84)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9e6c369391dfa84)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9e6c369391dfa84)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9e6c369391dfa84)]
    fn rust_f9e6c369391dfa84(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9e6c369391dfa84"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9e6c369391dfa84(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9E6C369391DFA84,
        GROUP_NAME,
        "count_rust_m_f9e6c369391dfa84"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9e6c369391dfa84)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9e6c369391dfa84)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9e6c369391dfa84)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9e6c369391dfa84)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9e6c369391dfa84)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9e6c369391dfa84)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9e6c369391dfa84)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9e6c369391dfa84)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9e6c369391dfa84)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9e6c369391dfa84)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9e6c369391dfa84)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9e6c369391dfa84)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9e6c369391dfa84)]
    fn reference_f9e6c369391dfa84(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9e6c369391dfa84"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09505e07b5de991b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_09505E07B5DE991B, GROUP_NAME, "count_rust_b_09505e07b5de991b")]
    #[bench::empty(args = (0usize), setup = setup_rust_09505e07b5de991b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09505e07b5de991b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09505e07b5de991b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09505e07b5de991b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09505e07b5de991b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09505e07b5de991b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09505e07b5de991b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09505e07b5de991b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09505e07b5de991b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09505e07b5de991b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09505e07b5de991b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09505e07b5de991b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09505e07b5de991b)]
    fn rust_09505e07b5de991b(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09505e07b5de991b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09505e07b5de991b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09505E07B5DE991B,
        GROUP_NAME,
        "count_rust_b_09505e07b5de991b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09505e07b5de991b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09505e07b5de991b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09505e07b5de991b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09505e07b5de991b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09505e07b5de991b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09505e07b5de991b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09505e07b5de991b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09505e07b5de991b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09505e07b5de991b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09505e07b5de991b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09505e07b5de991b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09505e07b5de991b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09505e07b5de991b)]
    fn reference_09505e07b5de991b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09505e07b5de991b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cb7b29ab035ac0ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CB7B29AB035AC0EC, GROUP_NAME, "count_rust_i_b_cb7b29ab035ac0ec")]
    #[bench::empty(args = (0usize), setup = setup_rust_cb7b29ab035ac0ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb7b29ab035ac0ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb7b29ab035ac0ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb7b29ab035ac0ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb7b29ab035ac0ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb7b29ab035ac0ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb7b29ab035ac0ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb7b29ab035ac0ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb7b29ab035ac0ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb7b29ab035ac0ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb7b29ab035ac0ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb7b29ab035ac0ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb7b29ab035ac0ec)]
    fn rust_cb7b29ab035ac0ec(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb7b29ab035ac0ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb7b29ab035ac0ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB7B29AB035AC0EC,
        GROUP_NAME,
        "count_rust_i_b_cb7b29ab035ac0ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb7b29ab035ac0ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb7b29ab035ac0ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb7b29ab035ac0ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb7b29ab035ac0ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb7b29ab035ac0ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb7b29ab035ac0ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb7b29ab035ac0ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb7b29ab035ac0ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb7b29ab035ac0ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb7b29ab035ac0ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb7b29ab035ac0ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb7b29ab035ac0ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb7b29ab035ac0ec)]
    fn reference_cb7b29ab035ac0ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb7b29ab035ac0ec"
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
                criterion::BenchmarkId::new(RUST_F9E6C369391DFA84.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9e6c369391dfa84(regime);
                    bencher.iter(|| rust_f9e6c369391dfa84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9E6C369391DFA84.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9e6c369391dfa84(regime);
                    bencher.iter(|| reference_f9e6c369391dfa84(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09505E07B5DE991B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09505e07b5de991b(regime);
                    bencher.iter(|| rust_09505e07b5de991b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09505E07B5DE991B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09505e07b5de991b(regime);
                    bencher.iter(|| reference_09505e07b5de991b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CB7B29AB035AC0EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb7b29ab035ac0ec(regime);
                    bencher.iter(|| rust_cb7b29ab035ac0ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB7B29AB035AC0EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb7b29ab035ac0ec(regime);
                    bencher.iter(|| reference_cb7b29ab035ac0ec(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_F9E6C369391DFA84 , REFERENCE_F9E6C369391DFA84 , RUST_09505E07B5DE991B , REFERENCE_09505E07B5DE991B , RUST_CB7B29AB035AC0EC , REFERENCE_CB7B29AB035AC0EC] , } , } ,);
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
