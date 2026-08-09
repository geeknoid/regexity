//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_atomic_000";
regexity::regex!(
    Native0,
    "(?:0x)?(\\p{XDigit}++)\\s++(?:0x)?(\\p{XDigit}++)(?:\\s++#.*)?",
    dialect = Java
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "(?:0x)?(\\p{XDigit}++)\\s++(?:0x)?(\\p{XDigit}++)?\\s*+.*",
    dialect = Java
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "(?:8ea)?(\\p{XDigit}++)\\s++(\\p{XDigit}++)?\\s*+.*",
    dialect = Java
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "(?:0x)?+(\\p{XDigit}++)\\s++(?:0x|U\\+)?+(\\p{XDigit}++)?\\s*+(?:0x|U\\+)?(\\p{XDigit}++)?\\s*+.*",
    dialect = Java
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "^([^\\[\\]]+)((?>\\[\\])++)$", dialect = Java);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "0x(\\p{XDigit}++)\\s++(?:U\\+|0x)?(\\p{XDigit}++)(?:\\s++#.*)?",
    dialect = Java
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "0x(\\p{XDigit}++)\\s++U\\+(\\p{XDigit}++)(?:\\+(\\p{XDigit}++))?\\s++#.*",
    dialect = Java
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
static ENTRIES: [support::Entry; 7usize] = [
    support::Entry {
        local: 0usize,
        index: 887usize,
        id: "6dc6c934c4c60e45",
        pattern: "(?:0x)?(\\p{XDigit}++)\\s++(?:0x)?(\\p{XDigit}++)(?:\\s++#.*)?",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/jdk/src/classes/build/tools/charsetmapping/DBCS.java",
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
            "regex parse error:\n    (?:0x)?(\\p{XDigit}++)\\s++(?:0x)?(\\p{XDigit}++)(?:\\s++#.*)?\n            ^^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 888usize,
        id: "cf3a5cd8b34a4fa5",
        pattern: "(?:0x)?(\\p{XDigit}++)\\s++(?:0x)?(\\p{XDigit}++)?\\s*+.*",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/jdk/src/classes/build/tools/charsetmapping/Utils.java",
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
            "regex parse error:\n    (?:0x)?(\\p{XDigit}++)\\s++(?:0x)?(\\p{XDigit}++)?\\s*+.*\n            ^^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 890usize,
        id: "3700d4f3f48df6ba",
        pattern: "(?:8ea)?(\\p{XDigit}++)\\s++(\\p{XDigit}++)?\\s*+.*",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/jdk/src/classes/build/tools/charsetmapping/EUC_TW.java",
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
            "regex parse error:\n    (?:8ea)?(\\p{XDigit}++)\\s++(\\p{XDigit}++)?\\s*+.*\n             ^^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 889usize,
        id: "75d2e056d0b66289",
        pattern: "(?:0x)?+(\\p{XDigit}++)\\s++(?:0x|U\\+)?+(\\p{XDigit}++)?\\s*+(?:0x|U\\+)?(\\p{XDigit}++)?\\s*+.*",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/jdk/src/classes/build/tools/charsetmapping/HKSCS.java",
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
            "regex parse error:\n    (?:0x)?+(\\p{XDigit}++)\\s++(?:0x|U\\+)?+(\\p{XDigit}++)?\\s*+(?:0x|U\\+)?(\\p{XDigit}++)?\\s*+.*\n             ^^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 9807usize,
        id: "b591c7c15afe7dc4",
        pattern: "^([^\\[\\]]+)((?>\\[\\])++)$",
        engine: "Java Pattern",
        url: "https://github.com/junit-team/junit5/blob/9cd9a3cfb6cd98aec355bd49fc8d801058762441/junit-platform-commons/src/main/java/org/junit/platform/commons/util/ReflectionUtils.java",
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
            "regex parse error:\n    ^([^\\[\\]]+)((?>\\[\\])++)$\n                  ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 3688usize,
        id: "6826f525590dd49a",
        pattern: "0x(\\p{XDigit}++)\\s++(?:U\\+|0x)?(\\p{XDigit}++)(?:\\s++#.*)?",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/jdk/src/classes/build/tools/charsetmapping/SBCS.java",
        dialect: "java",
        native: Some(native_count_5),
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
            "regex parse error:\n    0x(\\p{XDigit}++)\\s++(?:U\\+|0x)?(\\p{XDigit}++)(?:\\s++#.*)?\n       ^^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 3689usize,
        id: "45591c5f6ffa5b40",
        pattern: "0x(\\p{XDigit}++)\\s++U\\+(\\p{XDigit}++)(?:\\+(\\p{XDigit}++))?\\s++#.*",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/jdk/src/classes/build/tools/charsetmapping/JIS0213.java",
        dialect: "java",
        native: Some(native_count_6),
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
            "regex parse error:\n    0x(\\p{XDigit}++)\\s++U\\+(\\p{XDigit}++)(?:\\+(\\p{XDigit}++))?\\s++#.*\n       ^^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_6dc6c934c4c60e45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6DC6C934C4C60E45,
        GROUP_NAME,
        "count_java_0x_p_xdigit_s_6dc6c934c4c60e45"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6dc6c934c4c60e45)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6dc6c934c4c60e45)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6dc6c934c4c60e45)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6dc6c934c4c60e45)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6dc6c934c4c60e45)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6dc6c934c4c60e45)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6dc6c934c4c60e45)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6dc6c934c4c60e45)]
    #[bench::space_run(args = (8usize), setup = setup_native_6dc6c934c4c60e45)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6dc6c934c4c60e45)]
    #[bench::alternating(args = (10usize), setup = setup_native_6dc6c934c4c60e45)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6dc6c934c4c60e45)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6dc6c934c4c60e45)]
    fn native_6dc6c934c4c60e45(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6dc6c934c4c60e45"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf3a5cd8b34a4fa5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF3A5CD8B34A4FA5,
        GROUP_NAME,
        "count_java_0x_p_xdigit_s_cf3a5cd8b34a4fa5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf3a5cd8b34a4fa5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf3a5cd8b34a4fa5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf3a5cd8b34a4fa5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf3a5cd8b34a4fa5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf3a5cd8b34a4fa5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf3a5cd8b34a4fa5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf3a5cd8b34a4fa5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf3a5cd8b34a4fa5)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf3a5cd8b34a4fa5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf3a5cd8b34a4fa5)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf3a5cd8b34a4fa5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf3a5cd8b34a4fa5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf3a5cd8b34a4fa5)]
    fn native_cf3a5cd8b34a4fa5(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf3a5cd8b34a4fa5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3700d4f3f48df6ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3700D4F3F48DF6BA,
        GROUP_NAME,
        "count_java_8ea_p_xdigit_s_3700d4f3f48df6ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3700d4f3f48df6ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3700d4f3f48df6ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3700d4f3f48df6ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3700d4f3f48df6ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3700d4f3f48df6ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3700d4f3f48df6ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3700d4f3f48df6ba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3700d4f3f48df6ba)]
    #[bench::space_run(args = (8usize), setup = setup_native_3700d4f3f48df6ba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3700d4f3f48df6ba)]
    #[bench::alternating(args = (10usize), setup = setup_native_3700d4f3f48df6ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3700d4f3f48df6ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3700d4f3f48df6ba)]
    fn native_3700d4f3f48df6ba(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3700d4f3f48df6ba"
        );
        std::hint::black_box(result)
    }
    fn setup_native_75d2e056d0b66289(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_75D2E056D0B66289,
        GROUP_NAME,
        "count_java_0x_p_xdigit_s_75d2e056d0b66289"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_75d2e056d0b66289)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_75d2e056d0b66289)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_75d2e056d0b66289)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_75d2e056d0b66289)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_75d2e056d0b66289)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_75d2e056d0b66289)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_75d2e056d0b66289)]
    #[bench::zero_run(args = (7usize), setup = setup_native_75d2e056d0b66289)]
    #[bench::space_run(args = (8usize), setup = setup_native_75d2e056d0b66289)]
    #[bench::newline_run(args = (9usize), setup = setup_native_75d2e056d0b66289)]
    #[bench::alternating(args = (10usize), setup = setup_native_75d2e056d0b66289)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_75d2e056d0b66289)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_75d2e056d0b66289)]
    fn native_75d2e056d0b66289(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_75d2e056d0b66289"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b591c7c15afe7dc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B591C7C15AFE7DC4,
        GROUP_NAME,
        "count_java_pattern_b591c7c15afe7dc4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b591c7c15afe7dc4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b591c7c15afe7dc4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b591c7c15afe7dc4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b591c7c15afe7dc4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b591c7c15afe7dc4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b591c7c15afe7dc4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b591c7c15afe7dc4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b591c7c15afe7dc4)]
    #[bench::space_run(args = (8usize), setup = setup_native_b591c7c15afe7dc4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b591c7c15afe7dc4)]
    #[bench::alternating(args = (10usize), setup = setup_native_b591c7c15afe7dc4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b591c7c15afe7dc4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b591c7c15afe7dc4)]
    fn native_b591c7c15afe7dc4(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b591c7c15afe7dc4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6826f525590dd49a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6826F525590DD49A,
        GROUP_NAME,
        "count_java_0x_p_xdigit_s_6826f525590dd49a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6826f525590dd49a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6826f525590dd49a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6826f525590dd49a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6826f525590dd49a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6826f525590dd49a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6826f525590dd49a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6826f525590dd49a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6826f525590dd49a)]
    #[bench::space_run(args = (8usize), setup = setup_native_6826f525590dd49a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6826f525590dd49a)]
    #[bench::alternating(args = (10usize), setup = setup_native_6826f525590dd49a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6826f525590dd49a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6826f525590dd49a)]
    fn native_6826f525590dd49a(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6826f525590dd49a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_45591c5f6ffa5b40(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_45591C5F6FFA5B40,
        GROUP_NAME,
        "count_java_0x_p_xdigit_s_45591c5f6ffa5b40"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_45591c5f6ffa5b40)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_45591c5f6ffa5b40)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_45591c5f6ffa5b40)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_45591c5f6ffa5b40)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_45591c5f6ffa5b40)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_45591c5f6ffa5b40)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_45591c5f6ffa5b40)]
    #[bench::zero_run(args = (7usize), setup = setup_native_45591c5f6ffa5b40)]
    #[bench::space_run(args = (8usize), setup = setup_native_45591c5f6ffa5b40)]
    #[bench::newline_run(args = (9usize), setup = setup_native_45591c5f6ffa5b40)]
    #[bench::alternating(args = (10usize), setup = setup_native_45591c5f6ffa5b40)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_45591c5f6ffa5b40)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_45591c5f6ffa5b40)]
    fn native_45591c5f6ffa5b40(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_45591c5f6ffa5b40"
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
                criterion::BenchmarkId::new(NATIVE_6DC6C934C4C60E45.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6dc6c934c4c60e45(regime);
                    bencher.iter(|| native_6dc6c934c4c60e45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF3A5CD8B34A4FA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf3a5cd8b34a4fa5(regime);
                    bencher.iter(|| native_cf3a5cd8b34a4fa5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3700D4F3F48DF6BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3700d4f3f48df6ba(regime);
                    bencher.iter(|| native_3700d4f3f48df6ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_75D2E056D0B66289.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_75d2e056d0b66289(regime);
                    bencher.iter(|| native_75d2e056d0b66289(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B591C7C15AFE7DC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b591c7c15afe7dc4(regime);
                    bencher.iter(|| native_b591c7c15afe7dc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6826F525590DD49A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6826f525590dd49a(regime);
                    bencher.iter(|| native_6826f525590dd49a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_45591C5F6FFA5B40.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_45591c5f6ffa5b40(regime);
                    bencher.iter(|| native_45591c5f6ffa5b40(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_6DC6C934C4C60E45 , NATIVE_CF3A5CD8B34A4FA5 , NATIVE_3700D4F3F48DF6BA , NATIVE_75D2E056D0B66289 , NATIVE_B591C7C15AFE7DC4 , NATIVE_6826F525590DD49A , NATIVE_45591C5F6FFA5B40] , } , } ,);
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
