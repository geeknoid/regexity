//! Count workloads for related dotnet expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_dotnet_alternation_ascii_anchored_001";
regexity::regex!(
    Native0,
    "(?:\\\\|\\/|^)(?:extras|extrafanart|behind the scenes|deleted scenes|featurettes|interviews|other|scenes|samples|shorts|trailers|theme[-_. ]music|backdrops)(?:\\\\|\\/)",
    dialect = DotNet
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(?:\\\\|\\/|^)(?:extras|extrafanart|behind the scenes|deleted scenes|featurettes|interviews|other|scenes|samples|shorts|trailers|theme[-_. ]music|backdrops)(?:\\\\|\\/)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^/var/lib/(docker|rancher|kubelet)(/|$)|^/(boot|etc)(/|$)|/docker(/var)?/aufs(/|$)|/\\.timemachine",
    dialect = DotNet
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^/var/lib/(docker|rancher|kubelet)(/|$)|^/(boot|etc)(/|$)|/docker(/var)?/aufs(/|$)|/\\.timemachine",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^%22|%22$", dialect = DotNet);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^%22|%22$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
static ENTRIES: [support::Entry; 3usize] = [
    support::Entry {
        local: 0usize,
        index: 998usize,
        id: "0fd11831d2d1d448",
        pattern: "(?:\\\\|\\/|^)(?:extras|extrafanart|behind the scenes|deleted scenes|featurettes|interviews|other|scenes|samples|shorts|trailers|theme[-_. ]music|backdrops)(?:\\\\|\\/)",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/MediaFiles/DiskScanService.cs",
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
        index: 10489usize,
        id: "b42309b043121cf0",
        pattern: "^/var/lib/(docker|rancher|kubelet)(/|$)|^/(boot|etc)(/|$)|/docker(/var)?/aufs(/|$)|/\\.timemachine",
        engine: ".NET Regex",
        url: "https://github.com/Sonarr/Sonarr/blob/022f69e14bc333588bc775b9cab98f5e8f12df0c/src/NzbDrone.Core/DiskSpace/DiskSpaceService.cs",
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
    support::Entry {
        local: 2usize,
        index: 8709usize,
        id: "e3fbfa9f40e552fd",
        pattern: "^%22|%22$",
        engine: ".NET Regex",
        url: "https://github.com/Azure/azure-powershell/blob/5545850085d33463c88c22c10b10d92aa20a320a/src/Resources/MSGraph.Autorest/custom/CSharp/Module.cs",
        dialect: "dotnet",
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
    fn setup_rust_0fd11831d2d1d448(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0FD11831D2D1D448,
        GROUP_NAME,
        "count_rust_extras_extrafanart_behind_th_0fd11831d2d1d448"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0fd11831d2d1d448)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0fd11831d2d1d448)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0fd11831d2d1d448)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0fd11831d2d1d448)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0fd11831d2d1d448)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0fd11831d2d1d448)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0fd11831d2d1d448)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0fd11831d2d1d448)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0fd11831d2d1d448)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0fd11831d2d1d448)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0fd11831d2d1d448)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0fd11831d2d1d448)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0fd11831d2d1d448)]
    fn rust_0fd11831d2d1d448(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0fd11831d2d1d448"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0fd11831d2d1d448(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0FD11831D2D1D448,
        GROUP_NAME,
        "count_rust_extras_extrafanart_behind_th_0fd11831d2d1d448"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0fd11831d2d1d448)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0fd11831d2d1d448)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0fd11831d2d1d448)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0fd11831d2d1d448)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0fd11831d2d1d448)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0fd11831d2d1d448)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0fd11831d2d1d448)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0fd11831d2d1d448)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0fd11831d2d1d448)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0fd11831d2d1d448)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0fd11831d2d1d448)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0fd11831d2d1d448)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0fd11831d2d1d448)]
    fn reference_0fd11831d2d1d448(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0fd11831d2d1d448"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b42309b043121cf0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B42309B043121CF0,
        GROUP_NAME,
        "count_dotnet_var_lib_docker_rancher_b42309b043121cf0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b42309b043121cf0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b42309b043121cf0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b42309b043121cf0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b42309b043121cf0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b42309b043121cf0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b42309b043121cf0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b42309b043121cf0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b42309b043121cf0)]
    #[bench::space_run(args = (8usize), setup = setup_native_b42309b043121cf0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b42309b043121cf0)]
    #[bench::alternating(args = (10usize), setup = setup_native_b42309b043121cf0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b42309b043121cf0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b42309b043121cf0)]
    fn native_b42309b043121cf0(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b42309b043121cf0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b42309b043121cf0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B42309B043121CF0,
        GROUP_NAME,
        "count_rust_var_lib_docker_rancher_b42309b043121cf0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b42309b043121cf0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b42309b043121cf0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b42309b043121cf0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b42309b043121cf0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b42309b043121cf0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b42309b043121cf0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b42309b043121cf0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b42309b043121cf0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b42309b043121cf0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b42309b043121cf0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b42309b043121cf0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b42309b043121cf0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b42309b043121cf0)]
    fn rust_b42309b043121cf0(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b42309b043121cf0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b42309b043121cf0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B42309B043121CF0,
        GROUP_NAME,
        "count_rust_var_lib_docker_rancher_b42309b043121cf0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b42309b043121cf0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b42309b043121cf0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b42309b043121cf0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b42309b043121cf0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b42309b043121cf0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b42309b043121cf0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b42309b043121cf0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b42309b043121cf0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b42309b043121cf0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b42309b043121cf0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b42309b043121cf0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b42309b043121cf0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b42309b043121cf0)]
    fn reference_b42309b043121cf0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b42309b043121cf0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e3fbfa9f40e552fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E3FBFA9F40E552FD,
        GROUP_NAME,
        "count_dotnet_22_22_e3fbfa9f40e552fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e3fbfa9f40e552fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e3fbfa9f40e552fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e3fbfa9f40e552fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e3fbfa9f40e552fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e3fbfa9f40e552fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e3fbfa9f40e552fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e3fbfa9f40e552fd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e3fbfa9f40e552fd)]
    #[bench::space_run(args = (8usize), setup = setup_native_e3fbfa9f40e552fd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e3fbfa9f40e552fd)]
    #[bench::alternating(args = (10usize), setup = setup_native_e3fbfa9f40e552fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e3fbfa9f40e552fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e3fbfa9f40e552fd)]
    fn native_e3fbfa9f40e552fd(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e3fbfa9f40e552fd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e3fbfa9f40e552fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E3FBFA9F40E552FD, GROUP_NAME, "count_rust_22_22_e3fbfa9f40e552fd")]
    #[bench::empty(args = (0usize), setup = setup_rust_e3fbfa9f40e552fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3fbfa9f40e552fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3fbfa9f40e552fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3fbfa9f40e552fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3fbfa9f40e552fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3fbfa9f40e552fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3fbfa9f40e552fd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3fbfa9f40e552fd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3fbfa9f40e552fd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3fbfa9f40e552fd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3fbfa9f40e552fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3fbfa9f40e552fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3fbfa9f40e552fd)]
    fn rust_e3fbfa9f40e552fd(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3fbfa9f40e552fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3fbfa9f40e552fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3FBFA9F40E552FD,
        GROUP_NAME,
        "count_rust_22_22_e3fbfa9f40e552fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3fbfa9f40e552fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3fbfa9f40e552fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3fbfa9f40e552fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3fbfa9f40e552fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3fbfa9f40e552fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3fbfa9f40e552fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3fbfa9f40e552fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3fbfa9f40e552fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3fbfa9f40e552fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3fbfa9f40e552fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3fbfa9f40e552fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3fbfa9f40e552fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3fbfa9f40e552fd)]
    fn reference_e3fbfa9f40e552fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3fbfa9f40e552fd"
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
                criterion::BenchmarkId::new(RUST_0FD11831D2D1D448.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0fd11831d2d1d448(regime);
                    bencher.iter(|| rust_0fd11831d2d1d448(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0FD11831D2D1D448.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0fd11831d2d1d448(regime);
                    bencher.iter(|| reference_0fd11831d2d1d448(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B42309B043121CF0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b42309b043121cf0(regime);
                    bencher.iter(|| native_b42309b043121cf0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B42309B043121CF0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b42309b043121cf0(regime);
                    bencher.iter(|| rust_b42309b043121cf0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B42309B043121CF0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b42309b043121cf0(regime);
                    bencher.iter(|| reference_b42309b043121cf0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E3FBFA9F40E552FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e3fbfa9f40e552fd(regime);
                    bencher.iter(|| native_e3fbfa9f40e552fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E3FBFA9F40E552FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3fbfa9f40e552fd(regime);
                    bencher.iter(|| rust_e3fbfa9f40e552fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3FBFA9F40E552FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3fbfa9f40e552fd(regime);
                    bencher.iter(|| reference_e3fbfa9f40e552fd(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_0FD11831D2D1D448 , REFERENCE_0FD11831D2D1D448 , NATIVE_B42309B043121CF0 , RUST_B42309B043121CF0 , REFERENCE_B42309B043121CF0 , NATIVE_E3FBFA9F40E552FD , RUST_E3FBFA9F40E552FD , REFERENCE_E3FBFA9F40E552FD] , } , } ,);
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
