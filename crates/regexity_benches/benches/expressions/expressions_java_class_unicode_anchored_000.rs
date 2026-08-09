//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_class_unicode_anchored_000";
regexity::regex!(Native0, "^\\s\\*\\/$", dialect = Java);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^\\s\\*\\/$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^'[^']", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^'[^']", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "[^']'$", dialect = Java);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "[^']'$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
static ENTRIES: [support::Entry; 3usize] = [
    support::Entry {
        local: 0usize,
        index: 12285usize,
        id: "25def1f900d6851d",
        pattern: "^\\s\\*\\/$",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/jdk/src/classes/build/tools/charsetmapping/Utils.java",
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
        index: 8725usize,
        id: "a7052206257a60ff",
        pattern: "^'[^']",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/misc/theme-verifier/src/main/java/org/keycloak/themeverifier/VerifyMessageProperties.java",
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
    support::Entry {
        local: 2usize,
        index: 5860usize,
        id: "fad943ab034d4b27",
        pattern: "[^']'$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/misc/theme-verifier/src/main/java/org/keycloak/themeverifier/VerifyMessageProperties.java",
        dialect: "java",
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
    fn setup_native_25def1f900d6851d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_25DEF1F900D6851D, GROUP_NAME, "count_java_s_25def1f900d6851d")]
    #[bench::empty(args = (0usize), setup = setup_native_25def1f900d6851d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_25def1f900d6851d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_25def1f900d6851d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_25def1f900d6851d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_25def1f900d6851d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_25def1f900d6851d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_25def1f900d6851d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_25def1f900d6851d)]
    #[bench::space_run(args = (8usize), setup = setup_native_25def1f900d6851d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_25def1f900d6851d)]
    #[bench::alternating(args = (10usize), setup = setup_native_25def1f900d6851d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_25def1f900d6851d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_25def1f900d6851d)]
    fn native_25def1f900d6851d(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_25def1f900d6851d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_25def1f900d6851d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_25DEF1F900D6851D, GROUP_NAME, "count_rust_s_25def1f900d6851d")]
    #[bench::empty(args = (0usize), setup = setup_rust_25def1f900d6851d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_25def1f900d6851d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_25def1f900d6851d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_25def1f900d6851d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_25def1f900d6851d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_25def1f900d6851d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_25def1f900d6851d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_25def1f900d6851d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_25def1f900d6851d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_25def1f900d6851d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_25def1f900d6851d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_25def1f900d6851d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_25def1f900d6851d)]
    fn rust_25def1f900d6851d(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_25def1f900d6851d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_25def1f900d6851d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_25DEF1F900D6851D,
        GROUP_NAME,
        "count_rust_s_25def1f900d6851d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_25def1f900d6851d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_25def1f900d6851d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_25def1f900d6851d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_25def1f900d6851d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_25def1f900d6851d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_25def1f900d6851d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_25def1f900d6851d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_25def1f900d6851d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_25def1f900d6851d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_25def1f900d6851d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_25def1f900d6851d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_25def1f900d6851d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_25def1f900d6851d)]
    fn reference_25def1f900d6851d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_25def1f900d6851d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7052206257a60ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7052206257A60FF,
        GROUP_NAME,
        "count_rust_pattern_a7052206257a60ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7052206257a60ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7052206257a60ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7052206257a60ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7052206257a60ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7052206257a60ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7052206257a60ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7052206257a60ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7052206257a60ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7052206257a60ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7052206257a60ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7052206257a60ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7052206257a60ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7052206257a60ff)]
    fn rust_a7052206257a60ff(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7052206257a60ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7052206257a60ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7052206257A60FF,
        GROUP_NAME,
        "count_rust_pattern_a7052206257a60ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7052206257a60ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7052206257a60ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7052206257a60ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7052206257a60ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7052206257a60ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7052206257a60ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7052206257a60ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7052206257a60ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7052206257a60ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7052206257a60ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7052206257a60ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7052206257a60ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7052206257a60ff)]
    fn reference_a7052206257a60ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7052206257a60ff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fad943ab034d4b27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FAD943AB034D4B27,
        GROUP_NAME,
        "count_java_pattern_fad943ab034d4b27"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fad943ab034d4b27)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fad943ab034d4b27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fad943ab034d4b27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fad943ab034d4b27)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fad943ab034d4b27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fad943ab034d4b27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fad943ab034d4b27)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fad943ab034d4b27)]
    #[bench::space_run(args = (8usize), setup = setup_native_fad943ab034d4b27)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fad943ab034d4b27)]
    #[bench::alternating(args = (10usize), setup = setup_native_fad943ab034d4b27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fad943ab034d4b27)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fad943ab034d4b27)]
    fn native_fad943ab034d4b27(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fad943ab034d4b27"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fad943ab034d4b27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FAD943AB034D4B27,
        GROUP_NAME,
        "count_rust_pattern_fad943ab034d4b27"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fad943ab034d4b27)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fad943ab034d4b27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fad943ab034d4b27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fad943ab034d4b27)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fad943ab034d4b27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fad943ab034d4b27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fad943ab034d4b27)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fad943ab034d4b27)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fad943ab034d4b27)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fad943ab034d4b27)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fad943ab034d4b27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fad943ab034d4b27)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fad943ab034d4b27)]
    fn rust_fad943ab034d4b27(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fad943ab034d4b27"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fad943ab034d4b27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FAD943AB034D4B27,
        GROUP_NAME,
        "count_rust_pattern_fad943ab034d4b27"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fad943ab034d4b27)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fad943ab034d4b27)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fad943ab034d4b27)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fad943ab034d4b27)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fad943ab034d4b27)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fad943ab034d4b27)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fad943ab034d4b27)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fad943ab034d4b27)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fad943ab034d4b27)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fad943ab034d4b27)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fad943ab034d4b27)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fad943ab034d4b27)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fad943ab034d4b27)]
    fn reference_fad943ab034d4b27(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fad943ab034d4b27"
        );
        std::hint::black_box(result)
    }
    #[expect(
        clippy::too_many_lines,
        reason = "registers each fixed comparison separately"
    )]
    fn criterion_benchmarks(criterion: &mut criterion::Criterion) {
        let mut group = criterion.benchmark_group(GROUP_NAME);
        group.sample_size(20);
        group.warm_up_time(std::time::Duration::from_millis(500));
        group.measurement_time(std::time::Duration::from_secs(2));
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_25DEF1F900D6851D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_25def1f900d6851d(regime);
                    bencher.iter(|| native_25def1f900d6851d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_25DEF1F900D6851D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_25def1f900d6851d(regime);
                    bencher.iter(|| rust_25def1f900d6851d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_25DEF1F900D6851D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_25def1f900d6851d(regime);
                    bencher.iter(|| reference_25def1f900d6851d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7052206257A60FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7052206257a60ff(regime);
                    bencher.iter(|| rust_a7052206257a60ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7052206257A60FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7052206257a60ff(regime);
                    bencher.iter(|| reference_a7052206257a60ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FAD943AB034D4B27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fad943ab034d4b27(regime);
                    bencher.iter(|| native_fad943ab034d4b27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FAD943AB034D4B27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fad943ab034d4b27(regime);
                    bencher.iter(|| rust_fad943ab034d4b27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FAD943AB034D4B27.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fad943ab034d4b27(regime);
                    bencher.iter(|| reference_fad943ab034d4b27(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_25DEF1F900D6851D , RUST_25DEF1F900D6851D , REFERENCE_25DEF1F900D6851D , RUST_A7052206257A60FF , REFERENCE_A7052206257A60FF , NATIVE_FAD943AB034D4B27 , RUST_FAD943AB034D4B27 , REFERENCE_FAD943AB034D4B27] , } , } ,);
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
