//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_atomic_000";
regexity::regex!(
    Native0,
    "^(?<title>.+?)(?:\\W+(?:Part[-._ ](?<episode>One|Two|Three|Four|Five|Six|Seven|Eight|Nine)(?>[-._ ])))",
    dialect = DotNet
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "^(?<propertyName>[:A-Za-z_](?>[\\w\\.\\-:]*))(?:\\[\\s*(?<key>[:A-Za-z_](?>[\\w\\.\\-:]*))\\s*=\\s*(?:\"(?<value>(?:(?>[^\"\\\\]*)|\\\\.)*)\")\\s*\\])?(?:\\/|$)",
    dialect = DotNet
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
static ENTRIES: [support::Entry; 2usize] = [
    support::Entry {
        local: 0usize,
        index: 9412usize,
        id: "5075a5ff6c491045",
        pattern: "^(?<title>.+?)(?:\\W+(?:Part[-._ ](?<episode>One|Two|Three|Four|Five|Six|Seven|Eight|Nine)(?>[-._ ])))",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/Parser/Parser.cs",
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
            "regex parse error:\n    ^(?<title>.+?)(?:\\W+(?:Part[-._ ](?<episode>One|Two|Three|Four|Five|Six|Seven|Eight|Nine)(?>[-._ ])))\n                                                                                               ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 9371usize,
        id: "7364915f1be736c2",
        pattern: "^(?<propertyName>[:A-Za-z_](?>[\\w\\.\\-:]*))(?:\\[\\s*(?<key>[:A-Za-z_](?>[\\w\\.\\-:]*))\\s*=\\s*(?:\"(?<value>(?:(?>[^\"\\\\]*)|\\\\.)*)\")\\s*\\])?(?:\\/|$)",
        engine: ".NET Regex",
        url: "https://github.com/dotnet/docfx/blob/99467658e2303a46aa238e330e8172c341d586de/src/Docfx.Build.OverwriteDocuments/OverwriteUtility.cs",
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
            "regex parse error:\n    ^(?<propertyName>[:A-Za-z_](?>[\\w\\.\\-:]*))(?:\\[\\s*(?<key>[:A-Za-z_](?>[\\w\\.\\-:]*))\\s*=\\s*(?:\"(?<value>(?:(?>[^\"\\\\]*)|\\\\.)*)\")\\s*\\])?(?:\\/|$)\n                                 ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_5075a5ff6c491045(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5075A5FF6C491045,
        GROUP_NAME,
        "count_dotnet_title_w_part_episode_5075a5ff6c491045"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5075a5ff6c491045)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5075a5ff6c491045)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5075a5ff6c491045)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5075a5ff6c491045)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5075a5ff6c491045)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5075a5ff6c491045)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5075a5ff6c491045)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5075a5ff6c491045)]
    #[bench::space_run(args = (8usize), setup = setup_native_5075a5ff6c491045)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5075a5ff6c491045)]
    #[bench::alternating(args = (10usize), setup = setup_native_5075a5ff6c491045)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5075a5ff6c491045)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5075a5ff6c491045)]
    fn native_5075a5ff6c491045(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5075a5ff6c491045"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7364915f1be736c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7364915F1BE736C2,
        GROUP_NAME,
        "count_dotnet_propertyname_a_za_z_7364915f1be736c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7364915f1be736c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7364915f1be736c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7364915f1be736c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7364915f1be736c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7364915f1be736c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7364915f1be736c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7364915f1be736c2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7364915f1be736c2)]
    #[bench::space_run(args = (8usize), setup = setup_native_7364915f1be736c2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7364915f1be736c2)]
    #[bench::alternating(args = (10usize), setup = setup_native_7364915f1be736c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7364915f1be736c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7364915f1be736c2)]
    fn native_7364915f1be736c2(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7364915f1be736c2"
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
                criterion::BenchmarkId::new(NATIVE_5075A5FF6C491045.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5075a5ff6c491045(regime);
                    bencher.iter(|| native_5075a5ff6c491045(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7364915F1BE736C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7364915f1be736c2(regime);
                    bencher.iter(|| native_7364915f1be736c2(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_5075A5FF6C491045 , NATIVE_7364915F1BE736C2] , } , } ,);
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
