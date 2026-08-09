//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_foreign_syntax_001";
regexity::regex!(
    Native0,
    "^[^<>&\"'\\s\\v\\h$%!#?§,;:*~/\\\\|^=\\[\\]{}()`\\p{Cntrl}]+$",
    dialect = Java
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "^\\p{Graph}*$", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "^\\s*\\S+\\s*=>\\s*(\\S+)\\s+\\(0[xX]\\p{XDigit}+\\)",
    dialect = Java
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "import\\p{javaWhitespace}+(?<module>module\\p{javaWhitespace}+)?(?<static>static\\p{javaWhitespace}+)?(?<fullname>[\\p{L}\\p{N}_\\$\\.]+\\.(?<name>[\\p{L}\\p{N}_\\$]+|\\*))",
    dialect = Java
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "WINID\\s+(\\p{XDigit}{0,8})", dialect = Java);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
static ENTRIES: [support::Entry; 5usize] = [
    support::Entry {
        local: 0usize,
        index: 11366usize,
        id: "2a54afe1cfdac7e6",
        pattern: "^[^<>&\"'\\s\\v\\h$%!#?§,;:*~/\\\\|^=\\[\\]{}()`\\p{Cntrl}]+$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/userprofile/validator/UsernameProhibitedCharactersValidator.java",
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
            "regex parse error:\n    ^[^<>&\"'\\s\\v\\h$%!#?§,;:*~/\\\\|^=\\[\\]{}()`\\p{Cntrl}]+$\n                ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 12012usize,
        id: "11df7f15af18bad3",
        pattern: "^\\p{Graph}*$",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/core/src/main/java/org/elasticsearch/xpack/core/security/authz/privilege/ApplicationPrivilege.java",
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
            "regex parse error:\n    ^\\p{Graph}*$\n     ^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 12198usize,
        id: "b0da0bbbb6e44ce9",
        pattern: "^\\s*\\S+\\s*=>\\s*(\\S+)\\s+\\(0[xX]\\p{XDigit}+\\)",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.jpackage/linux/classes/jdk/jpackage/internal/LibProvidersLookup.java",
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
            "regex parse error:\n    ^\\s*\\S+\\s*=>\\s*(\\S+)\\s+\\(0[xX]\\p{XDigit}+\\)\n                                  ^^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 13471usize,
        id: "56f6fba7484455a7",
        pattern: "import\\p{javaWhitespace}+(?<module>module\\p{javaWhitespace}+)?(?<static>static\\p{javaWhitespace}+)?(?<fullname>[\\p{L}\\p{N}_\\$\\.]+\\.(?<name>[\\p{L}\\p{N}_\\$]+|\\*))",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.jshell/share/classes/jdk/jshell/Eval.java",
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
            "regex parse error:\n    import\\p{javaWhitespace}+(?<module>module\\p{javaWhitespace}+)?(?<static>static\\p{javaWhitespace}+)?(?<fullname>[\\p{L}\\p{N}_\\$\\.]+\\.(?<name>[\\p{L}\\p{N}_\\$]+|\\*))\n          ^^^^^^^^^^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 5236usize,
        id: "90264cb357974188",
        pattern: "WINID\\s+(\\p{XDigit}{0,8})",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.desktop/unix/classes/sun/awt/X11/XWM.java",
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
            "regex parse error:\n    WINID\\s+(\\p{XDigit}{0,8})\n             ^^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_2a54afe1cfdac7e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2A54AFE1CFDAC7E6,
        GROUP_NAME,
        "count_java_s_v_h_p_2a54afe1cfdac7e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2a54afe1cfdac7e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2a54afe1cfdac7e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2a54afe1cfdac7e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2a54afe1cfdac7e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2a54afe1cfdac7e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2a54afe1cfdac7e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2a54afe1cfdac7e6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2a54afe1cfdac7e6)]
    #[bench::space_run(args = (8usize), setup = setup_native_2a54afe1cfdac7e6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2a54afe1cfdac7e6)]
    #[bench::alternating(args = (10usize), setup = setup_native_2a54afe1cfdac7e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2a54afe1cfdac7e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2a54afe1cfdac7e6)]
    fn native_2a54afe1cfdac7e6(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2a54afe1cfdac7e6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_11df7f15af18bad3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_11DF7F15AF18BAD3,
        GROUP_NAME,
        "count_java_p_graph_11df7f15af18bad3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_11df7f15af18bad3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_11df7f15af18bad3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_11df7f15af18bad3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_11df7f15af18bad3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_11df7f15af18bad3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_11df7f15af18bad3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_11df7f15af18bad3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_11df7f15af18bad3)]
    #[bench::space_run(args = (8usize), setup = setup_native_11df7f15af18bad3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_11df7f15af18bad3)]
    #[bench::alternating(args = (10usize), setup = setup_native_11df7f15af18bad3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_11df7f15af18bad3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_11df7f15af18bad3)]
    fn native_11df7f15af18bad3(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_11df7f15af18bad3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b0da0bbbb6e44ce9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B0DA0BBBB6E44CE9,
        GROUP_NAME,
        "count_java_s_s_s_s_b0da0bbbb6e44ce9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b0da0bbbb6e44ce9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b0da0bbbb6e44ce9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b0da0bbbb6e44ce9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b0da0bbbb6e44ce9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b0da0bbbb6e44ce9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b0da0bbbb6e44ce9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b0da0bbbb6e44ce9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b0da0bbbb6e44ce9)]
    #[bench::space_run(args = (8usize), setup = setup_native_b0da0bbbb6e44ce9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b0da0bbbb6e44ce9)]
    #[bench::alternating(args = (10usize), setup = setup_native_b0da0bbbb6e44ce9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b0da0bbbb6e44ce9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b0da0bbbb6e44ce9)]
    fn native_b0da0bbbb6e44ce9(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b0da0bbbb6e44ce9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_56f6fba7484455a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_56F6FBA7484455A7,
        GROUP_NAME,
        "count_java_import_p_javawhitespace_modu_56f6fba7484455a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_56f6fba7484455a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_56f6fba7484455a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_56f6fba7484455a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_56f6fba7484455a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_56f6fba7484455a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_56f6fba7484455a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_56f6fba7484455a7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_56f6fba7484455a7)]
    #[bench::space_run(args = (8usize), setup = setup_native_56f6fba7484455a7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_56f6fba7484455a7)]
    #[bench::alternating(args = (10usize), setup = setup_native_56f6fba7484455a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_56f6fba7484455a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_56f6fba7484455a7)]
    fn native_56f6fba7484455a7(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_56f6fba7484455a7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_90264cb357974188(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_90264CB357974188,
        GROUP_NAME,
        "count_java_winid_s_p_xdigit_90264cb357974188"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_90264cb357974188)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_90264cb357974188)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_90264cb357974188)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_90264cb357974188)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_90264cb357974188)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_90264cb357974188)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_90264cb357974188)]
    #[bench::zero_run(args = (7usize), setup = setup_native_90264cb357974188)]
    #[bench::space_run(args = (8usize), setup = setup_native_90264cb357974188)]
    #[bench::newline_run(args = (9usize), setup = setup_native_90264cb357974188)]
    #[bench::alternating(args = (10usize), setup = setup_native_90264cb357974188)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_90264cb357974188)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_90264cb357974188)]
    fn native_90264cb357974188(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_90264cb357974188"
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
                criterion::BenchmarkId::new(NATIVE_2A54AFE1CFDAC7E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2a54afe1cfdac7e6(regime);
                    bencher.iter(|| native_2a54afe1cfdac7e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_11DF7F15AF18BAD3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_11df7f15af18bad3(regime);
                    bencher.iter(|| native_11df7f15af18bad3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B0DA0BBBB6E44CE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b0da0bbbb6e44ce9(regime);
                    bencher.iter(|| native_b0da0bbbb6e44ce9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_56F6FBA7484455A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_56f6fba7484455a7(regime);
                    bencher.iter(|| native_56f6fba7484455a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_90264CB357974188.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_90264cb357974188(regime);
                    bencher.iter(|| native_90264cb357974188(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_2A54AFE1CFDAC7E6 , NATIVE_11DF7F15AF18BAD3 , NATIVE_B0DA0BBBB6E44CE9 , NATIVE_56F6FBA7484455A7 , NATIVE_90264CB357974188] , } , } ,);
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
