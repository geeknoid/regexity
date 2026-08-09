//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_foreign_syntax_000";
regexity::regex!(
    Native0,
    "(?-u)(?:^|(?:\\s*[,;]\\s*))([^\\x00-\\x20\\(\\)<>@,;:\\\\\"/\\[\\]\\?=\\{\\}\\x7F]+)(?:=((?:[^\\x00-\\x20\\(\\)<>@,;:\\\\\"/\\[\\]\\?=\\{\\}\\x7F]+|(?:\"(?:[^\"\\\\]|\\\\.)*\"))))?",
    dialect = Rust
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
static ENTRIES: [support::Entry; 1usize] = [support::Entry {
    local: 0usize,
    index: 834usize,
    id: "6e19a0811b8a550a",
    pattern: "(?-u)(?:^|(?:\\s*[,;]\\s*))([^\\x00-\\x20\\(\\)<>@,;:\\\\\"/\\[\\]\\?=\\{\\}\\x7F]+)(?:=((?:[^\\x00-\\x20\\(\\)<>@,;:\\\\\"/\\[\\]\\?=\\{\\}\\x7F]+|(?:\"(?:[^\"\\\\]|\\\\.)*\"))))?",
    engine: "Rust regex",
    url: "https://github.com/cloudflare/pingora/blob/09696b51bc59315353d96686355861604d0bb48c/pingora-cache/src/cache_control.rs#L362",
    dialect: "rust",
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
        "regex parse error:\n    (?-u)(?:^|(?:\\s*[,;]\\s*))([^\\x00-\\x20\\(\\)<>@,;:\\\\\"/\\[\\]\\?=\\{\\}\\x7F]+)(?:=((?:[^\\x00-\\x20\\(\\)<>@,;:\\\\\"/\\[\\]\\?=\\{\\}\\x7F]+|(?:\"(?:[^\"\\\\]|\\\\.)*\"))))?\n                              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\nerror: pattern can match invalid UTF-8",
    ),
    inputs: OnceLock::new(),
    reference: OnceLock::new(),
}];
mod measurements {
    use super::*;
    fn setup_native_6e19a0811b8a550a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6E19A0811B8A550A,
        GROUP_NAME,
        "count_rust_u_s_s_x00_6e19a0811b8a550a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6e19a0811b8a550a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6e19a0811b8a550a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6e19a0811b8a550a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6e19a0811b8a550a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6e19a0811b8a550a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6e19a0811b8a550a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6e19a0811b8a550a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6e19a0811b8a550a)]
    #[bench::space_run(args = (8usize), setup = setup_native_6e19a0811b8a550a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6e19a0811b8a550a)]
    #[bench::alternating(args = (10usize), setup = setup_native_6e19a0811b8a550a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6e19a0811b8a550a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6e19a0811b8a550a)]
    fn native_6e19a0811b8a550a(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6e19a0811b8a550a"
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
                criterion::BenchmarkId::new(NATIVE_6E19A0811B8A550A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6e19a0811b8a550a(regime);
                    bencher.iter(|| native_6e19a0811b8a550a(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_6E19A0811B8A550A] , } , } ,);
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
