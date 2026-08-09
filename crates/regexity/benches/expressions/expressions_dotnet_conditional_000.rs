//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_conditional_000";
regexity::regex!(
    Native0,
    "<(?<url>.*?)>;\\s*rel=(?<quoted>\")?(?<rel>(?(quoted).*?|[^,;]*))(?(quoted)\")",
    dialect = DotNet
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "^\\s*(?<Value>[+-])?\\s*(?<Tag>\\w{4})\\s*(\\[\\s*(?<Start>\\d+)?(\\s*(?<Separator>:)\\s*)?(?<End>\\d+)?\\s*\\])?\\s*(?(Value)()|(=\\s*(?<Value>\\d+|on|off)))?\\s*$",
    dialect = DotNet
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
static ENTRIES: [support::Entry; 2usize] = [
    support::Entry {
        local: 0usize,
        index: 4246usize,
        id: "1033e8f572b3d011",
        pattern: "<(?<url>.*?)>;\\s*rel=(?<quoted>\")?(?<rel>(?(quoted).*?|[^,;]*))(?(quoted)\")",
        engine: ".NET Regex",
        url: "https://github.com/PowerShell/PowerShell/blob/5e7d60bac8b5cfe798e92188882a774d19cf1642/src/Microsoft.PowerShell.Commands.Utility/commands/utility/WebCmdlet/Common/WebRequestPSCmdlet.Common.cs",
        dialect: "dotnet",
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
            "regex parse error:\n    <(?<url>.*?)>;\\s*rel=(?<quoted>\")?(?<rel>(?(quoted).*?|[^,;]*))(?(quoted)\")\n                                               ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 12071usize,
        id: "8e4e185035e63ba4",
        pattern: "^\\s*(?<Value>[+-])?\\s*(?<Tag>\\w{4})\\s*(\\[\\s*(?<Start>\\d+)?(\\s*(?<Separator>:)\\s*)?(?<End>\\d+)?\\s*\\])?\\s*(?(Value)()|(=\\s*(?<Value>\\d+|on|off)))?\\s*$",
        engine: ".NET Regex",
        url: "https://github.com/AvaloniaUI/Avalonia/blob/27667c71d0cf90b38bb185f11173788a614d9dd3/src/Avalonia.Base/Media/FontFeature.cs",
        dialect: "dotnet",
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
            "regex parse error:\n    ^\\s*(?<Value>[+-])?\\s*(?<Tag>\\w{4})\\s*(\\[\\s*(?<Start>\\d+)?(\\s*(?<Separator>:)\\s*)?(?<End>\\d+)?\\s*\\])?\\s*(?(Value)()|(=\\s*(?<Value>\\d+|on|off)))?\\s*$\n                                                                                                              ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_1033e8f572b3d011(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1033E8F572B3D011,
        GROUP_NAME,
        "count_dotnet_url_s_rel_quoted_1033e8f572b3d011"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1033e8f572b3d011)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1033e8f572b3d011)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1033e8f572b3d011)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1033e8f572b3d011)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1033e8f572b3d011)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1033e8f572b3d011)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1033e8f572b3d011)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1033e8f572b3d011)]
    #[bench::space_run(args = (8usize), setup = setup_native_1033e8f572b3d011)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1033e8f572b3d011)]
    #[bench::alternating(args = (10usize), setup = setup_native_1033e8f572b3d011)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1033e8f572b3d011)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1033e8f572b3d011)]
    fn native_1033e8f572b3d011(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1033e8f572b3d011"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8e4e185035e63ba4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8E4E185035E63BA4,
        GROUP_NAME,
        "count_dotnet_s_value_s_tag_8e4e185035e63ba4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8e4e185035e63ba4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8e4e185035e63ba4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8e4e185035e63ba4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8e4e185035e63ba4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8e4e185035e63ba4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8e4e185035e63ba4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8e4e185035e63ba4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8e4e185035e63ba4)]
    #[bench::space_run(args = (8usize), setup = setup_native_8e4e185035e63ba4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8e4e185035e63ba4)]
    #[bench::alternating(args = (10usize), setup = setup_native_8e4e185035e63ba4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8e4e185035e63ba4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8e4e185035e63ba4)]
    fn native_8e4e185035e63ba4(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8e4e185035e63ba4"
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
                criterion::BenchmarkId::new(NATIVE_1033E8F572B3D011.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1033e8f572b3d011(regime);
                    bencher.iter(|| native_1033e8f572b3d011(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8E4E185035E63BA4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8e4e185035e63ba4(regime);
                    bencher.iter(|| native_8e4e185035e63ba4(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_1033E8F572B3D011 , NATIVE_8E4E185035E63BA4] , } , } ,);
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
