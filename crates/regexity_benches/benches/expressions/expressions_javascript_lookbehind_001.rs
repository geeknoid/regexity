//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_lookbehind_001";
regexity::regex!(Native0, "(?<=● {2}).*$", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "@charset(?:\\s*(?:\"(?:[^\"]|(?<=\\\\)\")*\"|'(?:[^']|(?<=\\\\)')*').*?|[^;]*);",
    dialect = JavaScript
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "@import(?:\\s*(?:url\\([^)]*\\)|\"(?:[^\"]|(?<=\\\\)\")*\"|'(?:[^']|(?<=\\\\)')*').*?|[^;]*);",
    dialect = JavaScript
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "\\s*\\/\\/.*$(?<!,)", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "^@?[a-z0-9][a-zA-Z0-9_-]*(?<![_-])$",
    dialect = JavaScript
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
static ENTRIES: [support::Entry; 5usize] = [
    support::Entry {
        local: 0usize,
        index: 1307usize,
        id: "f826fbdd14e8e744",
        pattern: "(?<=● {2}).*$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/jestjs/jest/blob/e95d9dbbec2a727c304ba34130b6ab1a4533e765/packages/jest-core/src/collectHandles.ts",
        dialect: "javascript",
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
            "regex parse error:\n    (?<=● {2}).*$\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 4563usize,
        id: "74c3643b35e05a91",
        pattern: "@charset(?:\\s*(?:\"(?:[^\"]|(?<=\\\\)\")*\"|'(?:[^']|(?<=\\\\)')*').*?|[^;]*);",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/css.ts",
        dialect: "javascript",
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
            "regex parse error:\n    @charset(?:\\s*(?:\"(?:[^\"]|(?<=\\\\)\")*\"|'(?:[^']|(?<=\\\\)')*').*?|[^;]*);\n                              ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 4566usize,
        id: "f3040062e6730463",
        pattern: "@import(?:\\s*(?:url\\([^)]*\\)|\"(?:[^\"]|(?<=\\\\)\")*\"|'(?:[^']|(?<=\\\\)')*').*?|[^;]*);",
        engine: "ECMAScript RegExp",
        url: "https://github.com/vitejs/vite/blob/57f0bf51a08dec0ec507258434cead9b72718e3f/packages/vite/src/node/plugins/css.ts",
        dialect: "javascript",
        native: Some(native_count_2),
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
            "regex parse error:\n    @import(?:\\s*(?:url\\([^)]*\\)|\"(?:[^\"]|(?<=\\\\)\")*\"|'(?:[^']|(?<=\\\\)')*').*?|[^;]*);\n                                          ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 8265usize,
        id: "892307dab22b665f",
        pattern: "\\s*\\/\\/.*$(?<!,)",
        engine: "ECMAScript RegExp",
        url: "https://github.com/eslint/eslint/blob/5634542be580750ffb1a5766470f9e9c72719696/lib/rule-tester/rule-tester.js",
        dialect: "javascript",
        native: Some(native_count_3),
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
            "regex parse error:\n    \\s*\\/\\/.*$(?<!,)\n              ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 10645usize,
        id: "930720c3b4e90117",
        pattern: "^@?[a-z0-9][a-zA-Z0-9_-]*(?<![_-])$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/tailwindlabs/tailwindcss/blob/90f8ff41c8e2a4d17bc76921e23e9d672123da76/packages/tailwindcss/src/variants.ts",
        dialect: "javascript",
        native: Some(native_count_4),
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
            "regex parse error:\n    ^@?[a-z0-9][a-zA-Z0-9_-]*(?<![_-])$\n                             ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_f826fbdd14e8e744(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F826FBDD14E8E744,
        GROUP_NAME,
        "count_javascript_2_f826fbdd14e8e744"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f826fbdd14e8e744)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f826fbdd14e8e744)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f826fbdd14e8e744)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f826fbdd14e8e744)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f826fbdd14e8e744)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f826fbdd14e8e744)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f826fbdd14e8e744)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f826fbdd14e8e744)]
    #[bench::space_run(args = (8usize), setup = setup_native_f826fbdd14e8e744)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f826fbdd14e8e744)]
    #[bench::alternating(args = (10usize), setup = setup_native_f826fbdd14e8e744)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f826fbdd14e8e744)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f826fbdd14e8e744)]
    fn native_f826fbdd14e8e744(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f826fbdd14e8e744"
        );
        std::hint::black_box(result)
    }
    fn setup_native_74c3643b35e05a91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_74C3643B35E05A91,
        GROUP_NAME,
        "count_javascript_charset_s_74c3643b35e05a91"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_74c3643b35e05a91)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_74c3643b35e05a91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_74c3643b35e05a91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_74c3643b35e05a91)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_74c3643b35e05a91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_74c3643b35e05a91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_74c3643b35e05a91)]
    #[bench::zero_run(args = (7usize), setup = setup_native_74c3643b35e05a91)]
    #[bench::space_run(args = (8usize), setup = setup_native_74c3643b35e05a91)]
    #[bench::newline_run(args = (9usize), setup = setup_native_74c3643b35e05a91)]
    #[bench::alternating(args = (10usize), setup = setup_native_74c3643b35e05a91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_74c3643b35e05a91)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_74c3643b35e05a91)]
    fn native_74c3643b35e05a91(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_74c3643b35e05a91"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f3040062e6730463(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F3040062E6730463,
        GROUP_NAME,
        "count_javascript_import_s_url_f3040062e6730463"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f3040062e6730463)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f3040062e6730463)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f3040062e6730463)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f3040062e6730463)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f3040062e6730463)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f3040062e6730463)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f3040062e6730463)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f3040062e6730463)]
    #[bench::space_run(args = (8usize), setup = setup_native_f3040062e6730463)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f3040062e6730463)]
    #[bench::alternating(args = (10usize), setup = setup_native_f3040062e6730463)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f3040062e6730463)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f3040062e6730463)]
    fn native_f3040062e6730463(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f3040062e6730463"
        );
        std::hint::black_box(result)
    }
    fn setup_native_892307dab22b665f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_892307DAB22B665F,
        GROUP_NAME,
        "count_javascript_s_892307dab22b665f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_892307dab22b665f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_892307dab22b665f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_892307dab22b665f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_892307dab22b665f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_892307dab22b665f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_892307dab22b665f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_892307dab22b665f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_892307dab22b665f)]
    #[bench::space_run(args = (8usize), setup = setup_native_892307dab22b665f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_892307dab22b665f)]
    #[bench::alternating(args = (10usize), setup = setup_native_892307dab22b665f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_892307dab22b665f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_892307dab22b665f)]
    fn native_892307dab22b665f(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_892307dab22b665f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_930720c3b4e90117(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_930720C3B4E90117,
        GROUP_NAME,
        "count_javascript_a_z0_9_a_930720c3b4e90117"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_930720c3b4e90117)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_930720c3b4e90117)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_930720c3b4e90117)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_930720c3b4e90117)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_930720c3b4e90117)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_930720c3b4e90117)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_930720c3b4e90117)]
    #[bench::zero_run(args = (7usize), setup = setup_native_930720c3b4e90117)]
    #[bench::space_run(args = (8usize), setup = setup_native_930720c3b4e90117)]
    #[bench::newline_run(args = (9usize), setup = setup_native_930720c3b4e90117)]
    #[bench::alternating(args = (10usize), setup = setup_native_930720c3b4e90117)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_930720c3b4e90117)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_930720c3b4e90117)]
    fn native_930720c3b4e90117(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_930720c3b4e90117"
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
                criterion::BenchmarkId::new(NATIVE_F826FBDD14E8E744.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f826fbdd14e8e744(regime);
                    bencher.iter(|| native_f826fbdd14e8e744(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_74C3643B35E05A91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_74c3643b35e05a91(regime);
                    bencher.iter(|| native_74c3643b35e05a91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F3040062E6730463.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f3040062e6730463(regime);
                    bencher.iter(|| native_f3040062e6730463(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_892307DAB22B665F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_892307dab22b665f(regime);
                    bencher.iter(|| native_892307dab22b665f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_930720C3B4E90117.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_930720c3b4e90117(regime);
                    bencher.iter(|| native_930720c3b4e90117(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_F826FBDD14E8E744 , NATIVE_74C3643B35E05A91 , NATIVE_F3040062E6730463 , NATIVE_892307DAB22B665F , NATIVE_930720C3B4E90117] , } , } ,);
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
