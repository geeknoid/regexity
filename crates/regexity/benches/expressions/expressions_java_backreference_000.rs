//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_backreference_000";
regexity::regex!(Native0, "(\\.)(\\1)+", dialect = Java);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "-----BEGIN ([!-,.-~ ]*)-----([^-]*)-----END \\1-----",
    dialect = Java
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "<(\\S+?)[^<>]*?>(.*?)</\\1>", dialect = Java);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "<(\\p{javaJavaIdentifierStart}\\p{javaJavaIdentifierPart}*):L[^;]*;(\\p{javaJavaIdentifierStart}\\p{javaJavaIdentifierPart}*):L[^;]*;>.*Ljava/util/(\\p{javaJavaIdentifierStart}(\\p{javaJavaIdentifierPart}|/)*)?Map<T\\1;T\\2;>;.*",
    dialect = Java
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "PRETTY_NAME=(\"?|'?)?([^\"']+)\\1", dialect = Java);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
static ENTRIES: [support::Entry; 5usize] = [
    support::Entry {
        local: 0usize,
        index: 2614usize,
        id: "6ddafd9b8b974f9f",
        pattern: "(\\.)(\\1)+",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.base/share/classes/jdk/internal/module/ModulePath.java",
        dialect: "java",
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
            "regex parse error:\n    (\\.)(\\1)+\n         ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 3332usize,
        id: "fb3233c9ef7288ae",
        pattern: "-----BEGIN ([!-,.-~ ]*)-----([^-]*)-----END \\1-----",
        engine: "Kotlin Regex (Java Pattern)",
        url: "https://github.com/square/okhttp/blob/b830f03c8f161883e0213c22c170c3d1f5f5eaa6/okhttp-tls/src/main/kotlin/okhttp3/tls/HeldCertificate.kt",
        dialect: "java",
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
            "regex parse error:\n    -----BEGIN ([!-,.-~ ]*)-----([^-]*)-----END \\1-----\n                                                ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 4263usize,
        id: "b4882deadeeac380",
        pattern: "<(\\S+?)[^<>]*?>(.*?)</\\1>",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/spellchecker/src/com/intellij/spellchecker/inspections/CommentSplitter.java",
        dialect: "java",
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
            "regex parse error:\n    <(\\S+?)[^<>]*?>(.*?)</\\1>\n                          ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 4264usize,
        id: "3b5827fba0dd06dc",
        pattern: "<(\\p{javaJavaIdentifierStart}\\p{javaJavaIdentifierPart}*):L[^;]*;(\\p{javaJavaIdentifierStart}\\p{javaJavaIdentifierPart}*):L[^;]*;>.*Ljava/util/(\\p{javaJavaIdentifierStart}(\\p{javaJavaIdentifierPart}|/)*)?Map<T\\1;T\\2;>;.*",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/main/java/edu/umd/cs/findbugs/ba/type/TypeFrameModelingVisitor.java",
        dialect: "java",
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
            "regex parse error:\n    <(\\p{javaJavaIdentifierStart}\\p{javaJavaIdentifierPart}*):L[^;]*;(\\p{javaJavaIdentifierStart}\\p{javaJavaIdentifierPart}*):L[^;]*;>.*Ljava/util/(\\p{javaJavaIdentifierStart}(\\p{javaJavaIdentifierPart}|/)*)?Map<T\\1;T\\2;>;.*\n                                                                                                                                                                                                                     ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 5065usize,
        id: "16a8c90b687ee8ad",
        pattern: "PRETTY_NAME=(\"?|'?)?([^\"']+)\\1",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/server/src/main/java/org/elasticsearch/monitor/os/OsProbe.java",
        dialect: "java",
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
            "regex parse error:\n    PRETTY_NAME=(\"?|'?)?([^\"']+)\\1\n                                ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_6ddafd9b8b974f9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_6DDAFD9B8B974F9F, GROUP_NAME, "count_java_1_6ddafd9b8b974f9f")]
    #[bench::empty(args = (0usize), setup = setup_native_6ddafd9b8b974f9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6ddafd9b8b974f9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6ddafd9b8b974f9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6ddafd9b8b974f9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6ddafd9b8b974f9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6ddafd9b8b974f9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6ddafd9b8b974f9f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6ddafd9b8b974f9f)]
    #[bench::space_run(args = (8usize), setup = setup_native_6ddafd9b8b974f9f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6ddafd9b8b974f9f)]
    #[bench::alternating(args = (10usize), setup = setup_native_6ddafd9b8b974f9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6ddafd9b8b974f9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6ddafd9b8b974f9f)]
    fn native_6ddafd9b8b974f9f(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6ddafd9b8b974f9f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fb3233c9ef7288ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FB3233C9EF7288AE,
        GROUP_NAME,
        "count_java_begin_end_1_fb3233c9ef7288ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fb3233c9ef7288ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fb3233c9ef7288ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fb3233c9ef7288ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fb3233c9ef7288ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fb3233c9ef7288ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fb3233c9ef7288ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fb3233c9ef7288ae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fb3233c9ef7288ae)]
    #[bench::space_run(args = (8usize), setup = setup_native_fb3233c9ef7288ae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fb3233c9ef7288ae)]
    #[bench::alternating(args = (10usize), setup = setup_native_fb3233c9ef7288ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fb3233c9ef7288ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fb3233c9ef7288ae)]
    fn native_fb3233c9ef7288ae(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fb3233c9ef7288ae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b4882deadeeac380(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_B4882DEADEEAC380, GROUP_NAME, "count_java_s_1_b4882deadeeac380")]
    #[bench::empty(args = (0usize), setup = setup_native_b4882deadeeac380)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b4882deadeeac380)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b4882deadeeac380)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b4882deadeeac380)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b4882deadeeac380)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b4882deadeeac380)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b4882deadeeac380)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b4882deadeeac380)]
    #[bench::space_run(args = (8usize), setup = setup_native_b4882deadeeac380)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b4882deadeeac380)]
    #[bench::alternating(args = (10usize), setup = setup_native_b4882deadeeac380)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b4882deadeeac380)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b4882deadeeac380)]
    fn native_b4882deadeeac380(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b4882deadeeac380"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3b5827fba0dd06dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3B5827FBA0DD06DC,
        GROUP_NAME,
        "count_java_p_javajavaidentifierstart_p_3b5827fba0dd06dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3b5827fba0dd06dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3b5827fba0dd06dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3b5827fba0dd06dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3b5827fba0dd06dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3b5827fba0dd06dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3b5827fba0dd06dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3b5827fba0dd06dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3b5827fba0dd06dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_3b5827fba0dd06dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3b5827fba0dd06dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_3b5827fba0dd06dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3b5827fba0dd06dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3b5827fba0dd06dc)]
    fn native_3b5827fba0dd06dc(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3b5827fba0dd06dc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_16a8c90b687ee8ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_16A8C90B687EE8AD,
        GROUP_NAME,
        "count_java_pretty_name_1_16a8c90b687ee8ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_16a8c90b687ee8ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_16a8c90b687ee8ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_16a8c90b687ee8ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_16a8c90b687ee8ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_16a8c90b687ee8ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_16a8c90b687ee8ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_16a8c90b687ee8ad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_16a8c90b687ee8ad)]
    #[bench::space_run(args = (8usize), setup = setup_native_16a8c90b687ee8ad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_16a8c90b687ee8ad)]
    #[bench::alternating(args = (10usize), setup = setup_native_16a8c90b687ee8ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_16a8c90b687ee8ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_16a8c90b687ee8ad)]
    fn native_16a8c90b687ee8ad(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_16a8c90b687ee8ad"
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
                criterion::BenchmarkId::new(NATIVE_6DDAFD9B8B974F9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6ddafd9b8b974f9f(regime);
                    bencher.iter(|| native_6ddafd9b8b974f9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FB3233C9EF7288AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fb3233c9ef7288ae(regime);
                    bencher.iter(|| native_fb3233c9ef7288ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B4882DEADEEAC380.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b4882deadeeac380(regime);
                    bencher.iter(|| native_b4882deadeeac380(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3B5827FBA0DD06DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3b5827fba0dd06dc(regime);
                    bencher.iter(|| native_3b5827fba0dd06dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_16A8C90B687EE8AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_16a8c90b687ee8ad(regime);
                    bencher.iter(|| native_16a8c90b687ee8ad(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_6DDAFD9B8B974F9F , NATIVE_FB3233C9EF7288AE , NATIVE_B4882DEADEEAC380 , NATIVE_3B5827FBA0DD06DC , NATIVE_16A8C90B687EE8AD] , } , } ,);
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
