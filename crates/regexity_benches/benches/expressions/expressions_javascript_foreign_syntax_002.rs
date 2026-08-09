//! Count workloads for related javascript expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_javascript_foreign_syntax_002";
regexity::regex!(Native0, "{(\\s*):catch\\s+$", dialect = JavaScript);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "{{path}}", dialect = JavaScript);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "{{buildId}}", dialect = JavaScript);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "{{platform}}", dialect = JavaScript);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "{{browser}}", dialect = JavaScript);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
static ENTRIES: [support::Entry; 5usize] = [
    support::Entry {
        local: 0usize,
        index: 13940usize,
        id: "3d33267c1b6cf249",
        pattern: "{(\\s*):catch\\s+$",
        engine: "ECMAScript RegExp",
        url: "https://github.com/sveltejs/svelte/blob/4d5139552dac8593c5e020846fa7ce8e96ea97b7/packages/svelte/src/compiler/phases/2-analyze/visitors/AwaitBlock.js",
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
            "regex parse error:\n    {(\\s*):catch\\s+$\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 13978usize,
        id: "2db0cf02a1671382",
        pattern: "{{path}}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/packages/browsers/src/CLI.ts",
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
            "regex parse error:\n    {{path}}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 13974usize,
        id: "63623376ea84bf6a",
        pattern: "{{buildId}}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/packages/browsers/src/CLI.ts",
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
            "regex parse error:\n    {{buildId}}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 13979usize,
        id: "c84ec28693f9739a",
        pattern: "{{platform}}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/packages/browsers/src/CLI.ts",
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
            "regex parse error:\n    {{platform}}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 13973usize,
        id: "e879c1e5979ae143",
        pattern: "{{browser}}",
        engine: "ECMAScript RegExp",
        url: "https://github.com/puppeteer/puppeteer/blob/18d58ff50af8075115c1c15916c97c16fac45796/packages/browsers/src/CLI.ts",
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
            "regex parse error:\n    {{browser}}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_3d33267c1b6cf249(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3D33267C1B6CF249,
        GROUP_NAME,
        "count_javascript_s_catch_s_3d33267c1b6cf249"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3d33267c1b6cf249)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3d33267c1b6cf249)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3d33267c1b6cf249)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3d33267c1b6cf249)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3d33267c1b6cf249)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3d33267c1b6cf249)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3d33267c1b6cf249)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3d33267c1b6cf249)]
    #[bench::space_run(args = (8usize), setup = setup_native_3d33267c1b6cf249)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3d33267c1b6cf249)]
    #[bench::alternating(args = (10usize), setup = setup_native_3d33267c1b6cf249)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3d33267c1b6cf249)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3d33267c1b6cf249)]
    fn native_3d33267c1b6cf249(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3d33267c1b6cf249"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2db0cf02a1671382(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2DB0CF02A1671382,
        GROUP_NAME,
        "count_javascript_path_2db0cf02a1671382"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2db0cf02a1671382)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2db0cf02a1671382)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2db0cf02a1671382)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2db0cf02a1671382)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2db0cf02a1671382)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2db0cf02a1671382)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2db0cf02a1671382)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2db0cf02a1671382)]
    #[bench::space_run(args = (8usize), setup = setup_native_2db0cf02a1671382)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2db0cf02a1671382)]
    #[bench::alternating(args = (10usize), setup = setup_native_2db0cf02a1671382)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2db0cf02a1671382)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2db0cf02a1671382)]
    fn native_2db0cf02a1671382(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2db0cf02a1671382"
        );
        std::hint::black_box(result)
    }
    fn setup_native_63623376ea84bf6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_63623376EA84BF6A,
        GROUP_NAME,
        "count_javascript_buildid_63623376ea84bf6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_63623376ea84bf6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_63623376ea84bf6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_63623376ea84bf6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_63623376ea84bf6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_63623376ea84bf6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_63623376ea84bf6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_63623376ea84bf6a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_63623376ea84bf6a)]
    #[bench::space_run(args = (8usize), setup = setup_native_63623376ea84bf6a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_63623376ea84bf6a)]
    #[bench::alternating(args = (10usize), setup = setup_native_63623376ea84bf6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_63623376ea84bf6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_63623376ea84bf6a)]
    fn native_63623376ea84bf6a(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_63623376ea84bf6a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c84ec28693f9739a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C84EC28693F9739A,
        GROUP_NAME,
        "count_javascript_platform_c84ec28693f9739a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c84ec28693f9739a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c84ec28693f9739a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c84ec28693f9739a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c84ec28693f9739a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c84ec28693f9739a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c84ec28693f9739a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c84ec28693f9739a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c84ec28693f9739a)]
    #[bench::space_run(args = (8usize), setup = setup_native_c84ec28693f9739a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c84ec28693f9739a)]
    #[bench::alternating(args = (10usize), setup = setup_native_c84ec28693f9739a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c84ec28693f9739a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c84ec28693f9739a)]
    fn native_c84ec28693f9739a(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c84ec28693f9739a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e879c1e5979ae143(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E879C1E5979AE143,
        GROUP_NAME,
        "count_javascript_browser_e879c1e5979ae143"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e879c1e5979ae143)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e879c1e5979ae143)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e879c1e5979ae143)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e879c1e5979ae143)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e879c1e5979ae143)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e879c1e5979ae143)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e879c1e5979ae143)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e879c1e5979ae143)]
    #[bench::space_run(args = (8usize), setup = setup_native_e879c1e5979ae143)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e879c1e5979ae143)]
    #[bench::alternating(args = (10usize), setup = setup_native_e879c1e5979ae143)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e879c1e5979ae143)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e879c1e5979ae143)]
    fn native_e879c1e5979ae143(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e879c1e5979ae143"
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
                criterion::BenchmarkId::new(NATIVE_3D33267C1B6CF249.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3d33267c1b6cf249(regime);
                    bencher.iter(|| native_3d33267c1b6cf249(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2DB0CF02A1671382.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2db0cf02a1671382(regime);
                    bencher.iter(|| native_2db0cf02a1671382(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_63623376EA84BF6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_63623376ea84bf6a(regime);
                    bencher.iter(|| native_63623376ea84bf6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C84EC28693F9739A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c84ec28693f9739a(regime);
                    bencher.iter(|| native_c84ec28693f9739a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E879C1E5979AE143.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e879c1e5979ae143(regime);
                    bencher.iter(|| native_e879c1e5979ae143(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_3D33267C1B6CF249 , NATIVE_2DB0CF02A1671382 , NATIVE_63623376EA84BF6A , NATIVE_C84EC28693F9739A , NATIVE_E879C1E5979AE143] , } , } ,);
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
