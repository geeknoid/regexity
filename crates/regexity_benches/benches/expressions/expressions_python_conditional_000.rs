//! Count workloads for related python expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_python_conditional_000";
regexity::regex!(
    Native0,
    "((takes)|(missing)) (?(2)from \\d+ to )?\\d+ (?(3)required )positional arguments?",
    dialect = Python
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "^(?P<paren>\\()?(\\d+|#|[ivxlcdm]+|[IVXLCDM]+|[a-zA-Z])(?(paren)\\)|\\.)(\\s+\\S|\\s*$)",
    dialect = Python
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
static ENTRIES: [support::Entry; 2usize] = [
    support::Entry {
        local: 0usize,
        index: 608usize,
        id: "c1ecbe4fb88ec103",
        pattern: "((takes)|(missing)) (?(2)from \\d+ to )?\\d+ (?(3)required )positional arguments?",
        engine: "Python re",
        url: "https://github.com/pandas-dev/pandas/blob/6eba694f5d8555717aea3acca35869537ba4856b/pandas/core/strings/object_array.py#L97",
        dialect: "python",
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
            "regex parse error:\n    ((takes)|(missing)) (?(2)from \\d+ to )?\\d+ (?(3)required )positional arguments?\n                          ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 9496usize,
        id: "06cff3148cb7a838",
        pattern: "^(?P<paren>\\()?(\\d+|#|[ivxlcdm]+|[IVXLCDM]+|[a-zA-Z])(?(paren)\\)|\\.)(\\s+\\S|\\s*$)",
        engine: "Python re",
        url: "https://github.com/sphinx-doc/sphinx/blob/e44a40eb2f810558ccd9da1425421270ccb81351/sphinx/ext/napoleon/docstring.py#L42",
        dialect: "python",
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
            "regex parse error:\n    ^(?P<paren>\\()?(\\d+|#|[ivxlcdm]+|[IVXLCDM]+|[a-zA-Z])(?(paren)\\)|\\.)(\\s+\\S|\\s*$)\n                                                           ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_c1ecbe4fb88ec103(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C1ECBE4FB88EC103,
        GROUP_NAME,
        "count_python_takes_missing_2_from_c1ecbe4fb88ec103"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c1ecbe4fb88ec103)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c1ecbe4fb88ec103)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c1ecbe4fb88ec103)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c1ecbe4fb88ec103)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c1ecbe4fb88ec103)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c1ecbe4fb88ec103)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c1ecbe4fb88ec103)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c1ecbe4fb88ec103)]
    #[bench::space_run(args = (8usize), setup = setup_native_c1ecbe4fb88ec103)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c1ecbe4fb88ec103)]
    #[bench::alternating(args = (10usize), setup = setup_native_c1ecbe4fb88ec103)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c1ecbe4fb88ec103)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c1ecbe4fb88ec103)]
    fn native_c1ecbe4fb88ec103(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c1ecbe4fb88ec103"
        );
        std::hint::black_box(result)
    }
    fn setup_native_06cff3148cb7a838(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_06CFF3148CB7A838,
        GROUP_NAME,
        "count_python_p_paren_d_ivxlcdm_06cff3148cb7a838"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_06cff3148cb7a838)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_06cff3148cb7a838)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_06cff3148cb7a838)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_06cff3148cb7a838)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_06cff3148cb7a838)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_06cff3148cb7a838)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_06cff3148cb7a838)]
    #[bench::zero_run(args = (7usize), setup = setup_native_06cff3148cb7a838)]
    #[bench::space_run(args = (8usize), setup = setup_native_06cff3148cb7a838)]
    #[bench::newline_run(args = (9usize), setup = setup_native_06cff3148cb7a838)]
    #[bench::alternating(args = (10usize), setup = setup_native_06cff3148cb7a838)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_06cff3148cb7a838)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_06cff3148cb7a838)]
    fn native_06cff3148cb7a838(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_06cff3148cb7a838"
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
                criterion::BenchmarkId::new(NATIVE_C1ECBE4FB88EC103.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c1ecbe4fb88ec103(regime);
                    bencher.iter(|| native_c1ecbe4fb88ec103(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_06CFF3148CB7A838.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_06cff3148cb7a838(regime);
                    bencher.iter(|| native_06cff3148cb7a838(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_C1ECBE4FB88EC103 , NATIVE_06CFF3148CB7A838] , } , } ,);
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
