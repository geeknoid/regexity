//! Count workloads for related go expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_go_class_unicode_002";
regexity::regex!(Native0, "[^0-9A-Fa-f]", dialect = Go);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "[^0-9A-Fa-f]", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "[^.a-zA-Z0-9_-]", dialect = Go);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "[^.a-zA-Z0-9_-]", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "[^ -:<-~\\p{L}]", dialect = Go);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "[^ -:<-~\\p{L}]", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "[\\s~+]", dialect = Go);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "[\\s~+]", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
static ENTRIES: [support::Entry; 4usize] = [
    support::Entry {
        local: 0usize,
        index: 15757usize,
        id: "e747efc9c8adfa61",
        pattern: "[^0-9A-Fa-f]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/netdata/netdata/blob/de17e777ef0e2c4de548782d6b7d6cee1850c4a5/src/go/tools/topology-oui-dataset/main.go#L31",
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
        index: 5891usize,
        id: "e881f0a0c7da14e3",
        pattern: "[^.a-zA-Z0-9_-]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/outputs/librato/librato.go",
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
        index: 5850usize,
        id: "f4d0bc8405dd559b",
        pattern: "[^ -:<-~\\p{L}]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/influxdata/telegraf/blob/669082efc21ea7f85d51412370ff64d7b41cc8d4/plugins/serializers/graphite/graphite.go",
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
    support::Entry {
        local: 3usize,
        index: 5746usize,
        id: "fa4b5f4ede94746b",
        pattern: "[\\s~+]",
        engine: "Go regexp (RE2)",
        url: "https://github.com/go-gitea/gitea/blob/90c43e8e782e303aff163d35b3f54522292b8258/models/user/user.go",
        dialect: "go",
        native: Some(native_count_3),
        rust: Some(rust_count_3),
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
    fn setup_rust_e747efc9c8adfa61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E747EFC9C8ADFA61,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_e747efc9c8adfa61"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e747efc9c8adfa61)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e747efc9c8adfa61)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e747efc9c8adfa61)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e747efc9c8adfa61)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e747efc9c8adfa61)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e747efc9c8adfa61)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e747efc9c8adfa61)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e747efc9c8adfa61)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e747efc9c8adfa61)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e747efc9c8adfa61)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e747efc9c8adfa61)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e747efc9c8adfa61)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e747efc9c8adfa61)]
    fn rust_e747efc9c8adfa61(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e747efc9c8adfa61"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e747efc9c8adfa61(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E747EFC9C8ADFA61,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_e747efc9c8adfa61"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e747efc9c8adfa61)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e747efc9c8adfa61)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e747efc9c8adfa61)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e747efc9c8adfa61)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e747efc9c8adfa61)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e747efc9c8adfa61)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e747efc9c8adfa61)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e747efc9c8adfa61)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e747efc9c8adfa61)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e747efc9c8adfa61)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e747efc9c8adfa61)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e747efc9c8adfa61)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e747efc9c8adfa61)]
    fn reference_e747efc9c8adfa61(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e747efc9c8adfa61"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e881f0a0c7da14e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E881F0A0C7DA14E3,
        GROUP_NAME,
        "count_rust_a_za_z0_9_e881f0a0c7da14e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e881f0a0c7da14e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e881f0a0c7da14e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e881f0a0c7da14e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e881f0a0c7da14e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e881f0a0c7da14e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e881f0a0c7da14e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e881f0a0c7da14e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e881f0a0c7da14e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e881f0a0c7da14e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e881f0a0c7da14e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e881f0a0c7da14e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e881f0a0c7da14e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e881f0a0c7da14e3)]
    fn rust_e881f0a0c7da14e3(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e881f0a0c7da14e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e881f0a0c7da14e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E881F0A0C7DA14E3,
        GROUP_NAME,
        "count_rust_a_za_z0_9_e881f0a0c7da14e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e881f0a0c7da14e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e881f0a0c7da14e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e881f0a0c7da14e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e881f0a0c7da14e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e881f0a0c7da14e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e881f0a0c7da14e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e881f0a0c7da14e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e881f0a0c7da14e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e881f0a0c7da14e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e881f0a0c7da14e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e881f0a0c7da14e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e881f0a0c7da14e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e881f0a0c7da14e3)]
    fn reference_e881f0a0c7da14e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e881f0a0c7da14e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f4d0bc8405dd559b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F4D0BC8405DD559B, GROUP_NAME, "count_rust_p_l_f4d0bc8405dd559b")]
    #[bench::empty(args = (0usize), setup = setup_rust_f4d0bc8405dd559b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f4d0bc8405dd559b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f4d0bc8405dd559b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f4d0bc8405dd559b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f4d0bc8405dd559b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f4d0bc8405dd559b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f4d0bc8405dd559b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f4d0bc8405dd559b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f4d0bc8405dd559b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f4d0bc8405dd559b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f4d0bc8405dd559b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f4d0bc8405dd559b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f4d0bc8405dd559b)]
    fn rust_f4d0bc8405dd559b(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f4d0bc8405dd559b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f4d0bc8405dd559b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F4D0BC8405DD559B,
        GROUP_NAME,
        "count_rust_p_l_f4d0bc8405dd559b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f4d0bc8405dd559b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f4d0bc8405dd559b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f4d0bc8405dd559b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f4d0bc8405dd559b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f4d0bc8405dd559b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f4d0bc8405dd559b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f4d0bc8405dd559b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f4d0bc8405dd559b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f4d0bc8405dd559b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f4d0bc8405dd559b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f4d0bc8405dd559b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f4d0bc8405dd559b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f4d0bc8405dd559b)]
    fn reference_f4d0bc8405dd559b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f4d0bc8405dd559b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa4b5f4ede94746b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FA4B5F4EDE94746B, GROUP_NAME, "count_rust_s_fa4b5f4ede94746b")]
    #[bench::empty(args = (0usize), setup = setup_rust_fa4b5f4ede94746b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa4b5f4ede94746b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa4b5f4ede94746b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa4b5f4ede94746b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa4b5f4ede94746b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa4b5f4ede94746b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa4b5f4ede94746b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa4b5f4ede94746b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa4b5f4ede94746b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa4b5f4ede94746b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa4b5f4ede94746b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa4b5f4ede94746b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa4b5f4ede94746b)]
    fn rust_fa4b5f4ede94746b(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa4b5f4ede94746b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa4b5f4ede94746b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA4B5F4EDE94746B,
        GROUP_NAME,
        "count_rust_s_fa4b5f4ede94746b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa4b5f4ede94746b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa4b5f4ede94746b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa4b5f4ede94746b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa4b5f4ede94746b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa4b5f4ede94746b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa4b5f4ede94746b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa4b5f4ede94746b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa4b5f4ede94746b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa4b5f4ede94746b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa4b5f4ede94746b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa4b5f4ede94746b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa4b5f4ede94746b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa4b5f4ede94746b)]
    fn reference_fa4b5f4ede94746b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa4b5f4ede94746b"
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
                criterion::BenchmarkId::new(RUST_E747EFC9C8ADFA61.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e747efc9c8adfa61(regime);
                    bencher.iter(|| rust_e747efc9c8adfa61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E747EFC9C8ADFA61.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e747efc9c8adfa61(regime);
                    bencher.iter(|| reference_e747efc9c8adfa61(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E881F0A0C7DA14E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e881f0a0c7da14e3(regime);
                    bencher.iter(|| rust_e881f0a0c7da14e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E881F0A0C7DA14E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e881f0a0c7da14e3(regime);
                    bencher.iter(|| reference_e881f0a0c7da14e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F4D0BC8405DD559B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f4d0bc8405dd559b(regime);
                    bencher.iter(|| rust_f4d0bc8405dd559b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F4D0BC8405DD559B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f4d0bc8405dd559b(regime);
                    bencher.iter(|| reference_f4d0bc8405dd559b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA4B5F4EDE94746B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa4b5f4ede94746b(regime);
                    bencher.iter(|| rust_fa4b5f4ede94746b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA4B5F4EDE94746B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa4b5f4ede94746b(regime);
                    bencher.iter(|| reference_fa4b5f4ede94746b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_E747EFC9C8ADFA61 , REFERENCE_E747EFC9C8ADFA61 , RUST_E881F0A0C7DA14E3 , REFERENCE_E881F0A0C7DA14E3 , RUST_F4D0BC8405DD559B , REFERENCE_F4D0BC8405DD559B , RUST_FA4B5F4EDE94746B , REFERENCE_FA4B5F4EDE94746B] , } , } ,);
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
