//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_alternation_unicode_anchored_002";
regexity::regex!(Native0, "^\\s*|[\\s-]*$", dialect = DotNet);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^\\s*|[\\s-]*$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(?:\\W|_|^)(?<english>\\beng\\b)|\n                                                                            (?<italian>\\b(?:ita|italian)\\b)|\n                                                                            (?<german>(?:swiss)?german\\b|videomann|ger[. ]dub|\\bger\\b)|\n                                                                            (?<flemish>flemish)|\n                                                                            (?<bulgarian>bgaudio)|\n                                                                            (?<romanian>rodubbed)|\n                                                                            (?<brazilian>\\b(dublado|pt-BR)\\b)|\n                                                                            (?<greek>greek)|\n                                                                            (?<french>\\b(?:FR|VO|VF|VFF|VFQ|VFI|VF2|TRUEFRENCH|FRENCH|FRE|FRA)\\b)|\n                                                                            (?<russian>\\b(?:rus|ru)\\b)|\n                                                                            (?<hungarian>\\b(?:HUNDUB|HUN)\\b)|\n                                                                            (?<hebrew>\\b(?:HebDub|HebDubbed)\\b)|\n                                                                            (?<polish>\\b(?:PL\\W?DUB|DUB\\W?PL|LEK\\W?PL|PL\\W?LEK)\\b)|\n                                                                            (?<chinese>\\[(?:CH[ST]|BIG5|GB)\\]|简|繁|字幕)|\n                                                                            (?<ukrainian>(?:(?:\\dx)?UKR))|\n                                                                            (?<spanish>\\b(?:español|castellano)\\b)|\n                                                                            (?<catalan>\\b(?:catalan?|catalán|català)\\b)|\n                                                                            (?<latvian>\\b(?:lat|lav|lv)\\b)|\n                                                                            (?<telugu>\\btel\\b)|\n                                                                            (?<vietnamese>\\bVIE\\b)|\n                                                                            (?<japanese>\\bJAP\\b)|\n                                                                            (?<korean>\\bKOR\\b)|\n                                                                            (?<urdu>\\burdu\\b)|\n                                                                            (?<romansh>\\b(?:romansh|rumantsch|romansch)\\b)|\n                                                                            (?<mongolian>\\b(?:mongolian|khalkha)\\b)|\n                                                                            (?<georgian>\\b(?:georgian|geo|ka|kat)\\b)|\n                                                                            (?<original>\\b(?:orig|original)\\b)",
    dialect = DotNet
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(?:\\W|_|^)(?<english>\\beng\\b)|\n                                                                            (?<italian>\\b(?:ita|italian)\\b)|\n                                                                            (?<german>(?:swiss)?german\\b|videomann|ger[. ]dub|\\bger\\b)|\n                                                                            (?<flemish>flemish)|\n                                                                            (?<bulgarian>bgaudio)|\n                                                                            (?<romanian>rodubbed)|\n                                                                            (?<brazilian>\\b(dublado|pt-BR)\\b)|\n                                                                            (?<greek>greek)|\n                                                                            (?<french>\\b(?:FR|VO|VF|VFF|VFQ|VFI|VF2|TRUEFRENCH|FRENCH|FRE|FRA)\\b)|\n                                                                            (?<russian>\\b(?:rus|ru)\\b)|\n                                                                            (?<hungarian>\\b(?:HUNDUB|HUN)\\b)|\n                                                                            (?<hebrew>\\b(?:HebDub|HebDubbed)\\b)|\n                                                                            (?<polish>\\b(?:PL\\W?DUB|DUB\\W?PL|LEK\\W?PL|PL\\W?LEK)\\b)|\n                                                                            (?<chinese>\\[(?:CH[ST]|BIG5|GB)\\]|简|繁|字幕)|\n                                                                            (?<ukrainian>(?:(?:\\dx)?UKR))|\n                                                                            (?<spanish>\\b(?:español|castellano)\\b)|\n                                                                            (?<catalan>\\b(?:catalan?|catalán|català)\\b)|\n                                                                            (?<latvian>\\b(?:lat|lav|lv)\\b)|\n                                                                            (?<telugu>\\btel\\b)|\n                                                                            (?<vietnamese>\\bVIE\\b)|\n                                                                            (?<japanese>\\bJAP\\b)|\n                                                                            (?<korean>\\bKOR\\b)|\n                                                                            (?<urdu>\\burdu\\b)|\n                                                                            (?<romansh>\\b(?:romansh|rumantsch|romansch)\\b)|\n                                                                            (?<mongolian>\\b(?:mongolian|khalkha)\\b)|\n                                                                            (?<georgian>\\b(?:georgian|geo|ka|kat)\\b)|\n                                                                            (?<original>\\b(?:orig|original)\\b)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
static ENTRIES: [support::Entry; 2usize] = [
    support::Entry {
        local: 0usize,
        index: 12251usize,
        id: "42fa38e9243d3f66",
        pattern: "^\\s*|[\\s-]*$",
        engine: ".NET Regex",
        url: "https://github.com/Jackett/Jackett/blob/6fe4926bc50d78b2f09ec4c1b2d6436f82cb65a9/src/Jackett.Common/Indexers/Definitions/BrasilTracker.cs",
        dialect: "dotnet",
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
        index: 988usize,
        id: "5300500c434b5893",
        pattern: "(?:\\W|_|^)(?<english>\\beng\\b)|\n                                                                            (?<italian>\\b(?:ita|italian)\\b)|\n                                                                            (?<german>(?:swiss)?german\\b|videomann|ger[. ]dub|\\bger\\b)|\n                                                                            (?<flemish>flemish)|\n                                                                            (?<bulgarian>bgaudio)|\n                                                                            (?<romanian>rodubbed)|\n                                                                            (?<brazilian>\\b(dublado|pt-BR)\\b)|\n                                                                            (?<greek>greek)|\n                                                                            (?<french>\\b(?:FR|VO|VF|VFF|VFQ|VFI|VF2|TRUEFRENCH|FRENCH|FRE|FRA)\\b)|\n                                                                            (?<russian>\\b(?:rus|ru)\\b)|\n                                                                            (?<hungarian>\\b(?:HUNDUB|HUN)\\b)|\n                                                                            (?<hebrew>\\b(?:HebDub|HebDubbed)\\b)|\n                                                                            (?<polish>\\b(?:PL\\W?DUB|DUB\\W?PL|LEK\\W?PL|PL\\W?LEK)\\b)|\n                                                                            (?<chinese>\\[(?:CH[ST]|BIG5|GB)\\]|简|繁|字幕)|\n                                                                            (?<ukrainian>(?:(?:\\dx)?UKR))|\n                                                                            (?<spanish>\\b(?:español|castellano)\\b)|\n                                                                            (?<catalan>\\b(?:catalan?|catalán|català)\\b)|\n                                                                            (?<latvian>\\b(?:lat|lav|lv)\\b)|\n                                                                            (?<telugu>\\btel\\b)|\n                                                                            (?<vietnamese>\\bVIE\\b)|\n                                                                            (?<japanese>\\bJAP\\b)|\n                                                                            (?<korean>\\bKOR\\b)|\n                                                                            (?<urdu>\\burdu\\b)|\n                                                                            (?<romansh>\\b(?:romansh|rumantsch|romansch)\\b)|\n                                                                            (?<mongolian>\\b(?:mongolian|khalkha)\\b)|\n                                                                            (?<georgian>\\b(?:georgian|geo|ka|kat)\\b)|\n                                                                            (?<original>\\b(?:orig|original)\\b)",
        engine: ".NET Regex",
        url: "https://github.com/Radarr/Radarr/blob/94ef97b1f1187aeeca20d658a747620df8980238/src/NzbDrone.Core/Parser/LanguageParser.cs",
        dialect: "dotnet",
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
    fn setup_native_42fa38e9243d3f66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_42FA38E9243D3F66,
        GROUP_NAME,
        "count_dotnet_s_s_42fa38e9243d3f66"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_42fa38e9243d3f66)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_42fa38e9243d3f66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_42fa38e9243d3f66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_42fa38e9243d3f66)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_42fa38e9243d3f66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_42fa38e9243d3f66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_42fa38e9243d3f66)]
    #[bench::zero_run(args = (7usize), setup = setup_native_42fa38e9243d3f66)]
    #[bench::space_run(args = (8usize), setup = setup_native_42fa38e9243d3f66)]
    #[bench::newline_run(args = (9usize), setup = setup_native_42fa38e9243d3f66)]
    #[bench::alternating(args = (10usize), setup = setup_native_42fa38e9243d3f66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_42fa38e9243d3f66)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_42fa38e9243d3f66)]
    fn native_42fa38e9243d3f66(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_42fa38e9243d3f66"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_42fa38e9243d3f66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_42FA38E9243D3F66, GROUP_NAME, "count_rust_s_s_42fa38e9243d3f66")]
    #[bench::empty(args = (0usize), setup = setup_rust_42fa38e9243d3f66)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_42fa38e9243d3f66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_42fa38e9243d3f66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_42fa38e9243d3f66)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_42fa38e9243d3f66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_42fa38e9243d3f66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_42fa38e9243d3f66)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_42fa38e9243d3f66)]
    #[bench::space_run(args = (8usize), setup = setup_rust_42fa38e9243d3f66)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_42fa38e9243d3f66)]
    #[bench::alternating(args = (10usize), setup = setup_rust_42fa38e9243d3f66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_42fa38e9243d3f66)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_42fa38e9243d3f66)]
    fn rust_42fa38e9243d3f66(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_42fa38e9243d3f66"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_42fa38e9243d3f66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_42FA38E9243D3F66,
        GROUP_NAME,
        "count_rust_s_s_42fa38e9243d3f66"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_42fa38e9243d3f66)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_42fa38e9243d3f66)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_42fa38e9243d3f66)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_42fa38e9243d3f66)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_42fa38e9243d3f66)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_42fa38e9243d3f66)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_42fa38e9243d3f66)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_42fa38e9243d3f66)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_42fa38e9243d3f66)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_42fa38e9243d3f66)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_42fa38e9243d3f66)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_42fa38e9243d3f66)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_42fa38e9243d3f66)]
    fn reference_42fa38e9243d3f66(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_42fa38e9243d3f66"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5300500c434b5893(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5300500C434B5893,
        GROUP_NAME,
        "count_dotnet_w_english_beng_b_5300500c434b5893"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5300500c434b5893)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5300500c434b5893)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5300500c434b5893)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5300500c434b5893)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5300500c434b5893)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5300500c434b5893)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5300500c434b5893)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5300500c434b5893)]
    #[bench::space_run(args = (8usize), setup = setup_native_5300500c434b5893)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5300500c434b5893)]
    #[bench::alternating(args = (10usize), setup = setup_native_5300500c434b5893)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5300500c434b5893)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5300500c434b5893)]
    fn native_5300500c434b5893(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5300500c434b5893"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5300500c434b5893(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5300500C434B5893,
        GROUP_NAME,
        "count_rust_w_english_beng_b_5300500c434b5893"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5300500c434b5893)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5300500c434b5893)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5300500c434b5893)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5300500c434b5893)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5300500c434b5893)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5300500c434b5893)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5300500c434b5893)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5300500c434b5893)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5300500c434b5893)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5300500c434b5893)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5300500c434b5893)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5300500c434b5893)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5300500c434b5893)]
    fn rust_5300500c434b5893(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5300500c434b5893"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5300500c434b5893(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5300500C434B5893,
        GROUP_NAME,
        "count_rust_w_english_beng_b_5300500c434b5893"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5300500c434b5893)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5300500c434b5893)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5300500c434b5893)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5300500c434b5893)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5300500c434b5893)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5300500c434b5893)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5300500c434b5893)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5300500c434b5893)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5300500c434b5893)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5300500c434b5893)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5300500c434b5893)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5300500c434b5893)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5300500c434b5893)]
    fn reference_5300500c434b5893(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5300500c434b5893"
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
                criterion::BenchmarkId::new(NATIVE_42FA38E9243D3F66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_42fa38e9243d3f66(regime);
                    bencher.iter(|| native_42fa38e9243d3f66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_42FA38E9243D3F66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_42fa38e9243d3f66(regime);
                    bencher.iter(|| rust_42fa38e9243d3f66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_42FA38E9243D3F66.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_42fa38e9243d3f66(regime);
                    bencher.iter(|| reference_42fa38e9243d3f66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5300500C434B5893.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5300500c434b5893(regime);
                    bencher.iter(|| native_5300500c434b5893(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5300500C434B5893.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5300500c434b5893(regime);
                    bencher.iter(|| rust_5300500c434b5893(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5300500C434B5893.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5300500c434b5893(regime);
                    bencher.iter(|| reference_5300500c434b5893(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_42FA38E9243D3F66 , RUST_42FA38E9243D3F66 , REFERENCE_42FA38E9243D3F66 , NATIVE_5300500C434B5893 , RUST_5300500C434B5893 , REFERENCE_5300500C434B5893] , } , } ,);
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
