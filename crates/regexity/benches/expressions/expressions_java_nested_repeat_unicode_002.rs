//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_nested_repeat_unicode_002";
regexity::regex!(
    Native0,
    "%(?:\\d+\\$)?(?:[-#+ 0,\\(<]*)?(?:\\d+)?(?:\\.\\d+)?([tT]?[a-zA-Z%])",
    dialect = Java
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "%(?:\\d+\\$)?(?:[-#+ 0,\\(<]*)?(?:\\d+)?(?:\\.\\d+)?([tT]?[a-zA-Z%])",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "Subject:(?:\\s+\\[PATCH.*])?\\s*(.+)",
    dialect = Java
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "Subject:(?:\\s+\\[PATCH.*])?\\s*(.+)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "<a(?:\\s+href\\s*=\\s*[\"']([^\"']*)[\"'])?\\s*>([^<]*)</a>",
    dialect = Java
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "<a(?:\\s+href\\s*=\\s*[\"']([^\"']*)[\"'])?\\s*>([^<]*)</a>",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(?:[\\p{L}\\p{N},'\\.\\s\\-_\\(\\)]|&[0-9]{2};)*",
    dialect = Java
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(?:[\\p{L}\\p{N},'\\.\\s\\-_\\(\\)]|&[0-9]{2};)*",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "( *#.*)?", dialect = Java);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "( *#.*)?", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(?<const>0|[0-9]+[mu]?s)|((?<min>0|[0-9]+[mu]?s) *<= *)?(?<delegate>[^=]+)?( *<= *(?<max>0|[0-9]+[mu]?s))?",
    dialect = Java
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(?<const>0|[0-9]+[mu]?s)|((?<min>0|[0-9]+[mu]?s) *<= *)?(?<delegate>[^=]+)?( *<= *(?<max>0|[0-9]+[mu]?s))?",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, ".*:.*|[0-9]+(\\.[0-9]+){3}", dialect = Java);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, ".*:.*|[0-9]+(\\.[0-9]+){3}", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "NaN|[+-]?Infinity|[+-]?\\d+(\\.\\d+)?([eE]([+-]?)\\d+)?",
    dialect = Java
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "NaN|[+-]?Infinity|[+-]?\\d+(\\.\\d+)?([eE]([+-]?)\\d+)?",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "\\?|\\*|\\{((?:\\{[^/]+?\\}|[^/{}]|\\\\[{}])+?)\\}",
    dialect = Java
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "\\?|\\*|\\{((?:\\{[^/]+?\\}|[^/{}]|\\\\[{}])+?)\\}",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
static ENTRIES: [support::Entry; 9usize] = [
    support::Entry {
        local: 0usize,
        index: 353usize,
        id: "7bf5e05b77b688b3",
        pattern: "%(?:\\d+\\$)?(?:[-#+ 0,\\(<]*)?(?:\\d+)?(?:\\.\\d+)?([tT]?[a-zA-Z%])",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/build-conventions/src/main/java/org/elasticsearch/gradle/internal/checkstyle/StringFormattingCheck.java",
        dialect: "java",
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
        index: 5176usize,
        id: "20cd33cf7299f3b5",
        pattern: "Subject:(?:\\s+\\[PATCH.*])?\\s*(.+)",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/vcs-impl/src/com/intellij/openapi/diff/impl/patch/PatchFileHeaderParser.java",
        dialect: "java",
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
        index: 4351usize,
        id: "fe433b181c2a113f",
        pattern: "<a(?:\\s+href\\s*=\\s*[\"']([^\"']*)[\"'])?\\s*>([^<]*)</a>",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/util/src/com/intellij/util/io/URLUtil.java",
        dialect: "java",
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
    support::Entry {
        local: 3usize,
        index: 939usize,
        id: "2a767dc7b49ed22f",
        pattern: "(?:[\\p{L}\\p{N},'\\.\\s\\-_\\(\\)]|&[0-9]{2};)*",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/theme/KeycloakSanitizerPolicy.java",
        dialect: "java",
        native: Some(native_count_3),
        rust: Some(rust_count_3),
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
        local: 4usize,
        index: 490usize,
        id: "e379abf5c383a2ba",
        pattern: "( *#.*)?",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/langtools/tools/propertiesparser/parser/MessageLine.java",
        dialect: "java",
        native: Some(native_count_4),
        rust: Some(rust_count_4),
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
        local: 5usize,
        index: 1317usize,
        id: "880f0a2bfd093531",
        pattern: "(?<const>0|[0-9]+[mu]?s)|((?<min>0|[0-9]+[mu]?s) *<= *)?(?<delegate>[^=]+)?( *<= *(?<max>0|[0-9]+[mu]?s))?",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/service/paxos/ContentionStrategy.java",
        dialect: "java",
        native: Some(native_count_5),
        rust: Some(rust_count_5),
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
        local: 6usize,
        index: 3446usize,
        id: "223fac502d38f8e5",
        pattern: ".*:.*|[0-9]+(\\.[0-9]+){3}",
        engine: "Java Pattern",
        url: "https://github.com/google/gson/blob/dae37cf0fe12235b76fb09f01118a0a8c8823f42/gson/src/main/java/com/google/gson/internal/bind/TypeAdapters.java",
        dialect: "java",
        native: Some(native_count_6),
        rust: Some(rust_count_6),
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
        local: 7usize,
        index: 5018usize,
        id: "9481241361f36d23",
        pattern: "NaN|[+-]?Infinity|[+-]?\\d+(\\.\\d+)?([eE]([+-]?)\\d+)?",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/utils/FBUtilities.java",
        dialect: "java",
        native: Some(native_count_7),
        rust: Some(rust_count_7),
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
        local: 8usize,
        index: 6941usize,
        id: "481306f6f8c0dcbb",
        pattern: "\\?|\\*|\\{((?:\\{[^/]+?\\}|[^/{}]|\\\\[{}])+?)\\}",
        engine: "Java Pattern",
        url: "https://github.com/spring-projects/spring-framework/blob/b28569119fe7193adb4035d156b00b701c810a89/spring-web/src/main/java/org/springframework/web/util/pattern/RegexPathElement.java",
        dialect: "java",
        native: Some(native_count_8),
        rust: Some(rust_count_8),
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
    fn setup_native_7bf5e05b77b688b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7BF5E05B77B688B3,
        GROUP_NAME,
        "count_java_d_0_d_d_7bf5e05b77b688b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7bf5e05b77b688b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7bf5e05b77b688b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7bf5e05b77b688b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7bf5e05b77b688b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7bf5e05b77b688b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7bf5e05b77b688b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7bf5e05b77b688b3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7bf5e05b77b688b3)]
    #[bench::space_run(args = (8usize), setup = setup_native_7bf5e05b77b688b3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7bf5e05b77b688b3)]
    #[bench::alternating(args = (10usize), setup = setup_native_7bf5e05b77b688b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7bf5e05b77b688b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7bf5e05b77b688b3)]
    fn native_7bf5e05b77b688b3(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7bf5e05b77b688b3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7bf5e05b77b688b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7BF5E05B77B688B3,
        GROUP_NAME,
        "count_rust_d_0_d_d_7bf5e05b77b688b3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7bf5e05b77b688b3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7bf5e05b77b688b3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7bf5e05b77b688b3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7bf5e05b77b688b3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7bf5e05b77b688b3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7bf5e05b77b688b3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7bf5e05b77b688b3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7bf5e05b77b688b3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7bf5e05b77b688b3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7bf5e05b77b688b3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7bf5e05b77b688b3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7bf5e05b77b688b3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7bf5e05b77b688b3)]
    fn rust_7bf5e05b77b688b3(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7bf5e05b77b688b3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7bf5e05b77b688b3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7BF5E05B77B688B3,
        GROUP_NAME,
        "count_rust_d_0_d_d_7bf5e05b77b688b3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7bf5e05b77b688b3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7bf5e05b77b688b3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7bf5e05b77b688b3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7bf5e05b77b688b3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7bf5e05b77b688b3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7bf5e05b77b688b3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7bf5e05b77b688b3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7bf5e05b77b688b3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7bf5e05b77b688b3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7bf5e05b77b688b3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7bf5e05b77b688b3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7bf5e05b77b688b3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7bf5e05b77b688b3)]
    fn reference_7bf5e05b77b688b3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7bf5e05b77b688b3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_20cd33cf7299f3b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_20CD33CF7299F3B5,
        GROUP_NAME,
        "count_java_subject_s_patch_s_20cd33cf7299f3b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_20cd33cf7299f3b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_20cd33cf7299f3b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_20cd33cf7299f3b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_20cd33cf7299f3b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_20cd33cf7299f3b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_20cd33cf7299f3b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_20cd33cf7299f3b5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_20cd33cf7299f3b5)]
    #[bench::space_run(args = (8usize), setup = setup_native_20cd33cf7299f3b5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_20cd33cf7299f3b5)]
    #[bench::alternating(args = (10usize), setup = setup_native_20cd33cf7299f3b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_20cd33cf7299f3b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_20cd33cf7299f3b5)]
    fn native_20cd33cf7299f3b5(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_20cd33cf7299f3b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20cd33cf7299f3b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_20CD33CF7299F3B5,
        GROUP_NAME,
        "count_rust_subject_s_patch_s_20cd33cf7299f3b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_20cd33cf7299f3b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20cd33cf7299f3b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20cd33cf7299f3b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20cd33cf7299f3b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20cd33cf7299f3b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20cd33cf7299f3b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20cd33cf7299f3b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20cd33cf7299f3b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20cd33cf7299f3b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20cd33cf7299f3b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20cd33cf7299f3b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20cd33cf7299f3b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20cd33cf7299f3b5)]
    fn rust_20cd33cf7299f3b5(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20cd33cf7299f3b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20cd33cf7299f3b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20CD33CF7299F3B5,
        GROUP_NAME,
        "count_rust_subject_s_patch_s_20cd33cf7299f3b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20cd33cf7299f3b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20cd33cf7299f3b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20cd33cf7299f3b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20cd33cf7299f3b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20cd33cf7299f3b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20cd33cf7299f3b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20cd33cf7299f3b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20cd33cf7299f3b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20cd33cf7299f3b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20cd33cf7299f3b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20cd33cf7299f3b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20cd33cf7299f3b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20cd33cf7299f3b5)]
    fn reference_20cd33cf7299f3b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20cd33cf7299f3b5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fe433b181c2a113f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FE433B181C2A113F,
        GROUP_NAME,
        "count_java_a_s_href_s_fe433b181c2a113f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fe433b181c2a113f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fe433b181c2a113f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fe433b181c2a113f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fe433b181c2a113f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fe433b181c2a113f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fe433b181c2a113f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fe433b181c2a113f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fe433b181c2a113f)]
    #[bench::space_run(args = (8usize), setup = setup_native_fe433b181c2a113f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fe433b181c2a113f)]
    #[bench::alternating(args = (10usize), setup = setup_native_fe433b181c2a113f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fe433b181c2a113f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fe433b181c2a113f)]
    fn native_fe433b181c2a113f(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fe433b181c2a113f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe433b181c2a113f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FE433B181C2A113F,
        GROUP_NAME,
        "count_rust_a_s_href_s_fe433b181c2a113f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fe433b181c2a113f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe433b181c2a113f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe433b181c2a113f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe433b181c2a113f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe433b181c2a113f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe433b181c2a113f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe433b181c2a113f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe433b181c2a113f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe433b181c2a113f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe433b181c2a113f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe433b181c2a113f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe433b181c2a113f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe433b181c2a113f)]
    fn rust_fe433b181c2a113f(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe433b181c2a113f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe433b181c2a113f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE433B181C2A113F,
        GROUP_NAME,
        "count_rust_a_s_href_s_fe433b181c2a113f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe433b181c2a113f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe433b181c2a113f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe433b181c2a113f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe433b181c2a113f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe433b181c2a113f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe433b181c2a113f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe433b181c2a113f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe433b181c2a113f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe433b181c2a113f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe433b181c2a113f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe433b181c2a113f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe433b181c2a113f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe433b181c2a113f)]
    fn reference_fe433b181c2a113f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe433b181c2a113f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2a767dc7b49ed22f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2A767DC7B49ED22F,
        GROUP_NAME,
        "count_java_p_l_p_n_2a767dc7b49ed22f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2a767dc7b49ed22f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2a767dc7b49ed22f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2a767dc7b49ed22f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2a767dc7b49ed22f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2a767dc7b49ed22f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2a767dc7b49ed22f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2a767dc7b49ed22f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2a767dc7b49ed22f)]
    #[bench::space_run(args = (8usize), setup = setup_native_2a767dc7b49ed22f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2a767dc7b49ed22f)]
    #[bench::alternating(args = (10usize), setup = setup_native_2a767dc7b49ed22f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2a767dc7b49ed22f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2a767dc7b49ed22f)]
    fn native_2a767dc7b49ed22f(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2a767dc7b49ed22f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2a767dc7b49ed22f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2A767DC7B49ED22F,
        GROUP_NAME,
        "count_rust_p_l_p_n_2a767dc7b49ed22f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2a767dc7b49ed22f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2a767dc7b49ed22f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2a767dc7b49ed22f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2a767dc7b49ed22f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2a767dc7b49ed22f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2a767dc7b49ed22f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2a767dc7b49ed22f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2a767dc7b49ed22f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2a767dc7b49ed22f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2a767dc7b49ed22f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2a767dc7b49ed22f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2a767dc7b49ed22f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2a767dc7b49ed22f)]
    fn rust_2a767dc7b49ed22f(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2a767dc7b49ed22f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2a767dc7b49ed22f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2A767DC7B49ED22F,
        GROUP_NAME,
        "count_rust_p_l_p_n_2a767dc7b49ed22f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2a767dc7b49ed22f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2a767dc7b49ed22f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2a767dc7b49ed22f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2a767dc7b49ed22f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2a767dc7b49ed22f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2a767dc7b49ed22f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2a767dc7b49ed22f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2a767dc7b49ed22f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2a767dc7b49ed22f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2a767dc7b49ed22f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2a767dc7b49ed22f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2a767dc7b49ed22f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2a767dc7b49ed22f)]
    fn reference_2a767dc7b49ed22f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2a767dc7b49ed22f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e379abf5c383a2ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E379ABF5C383A2BA,
        GROUP_NAME,
        "count_java_pattern_e379abf5c383a2ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e379abf5c383a2ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e379abf5c383a2ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e379abf5c383a2ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e379abf5c383a2ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e379abf5c383a2ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e379abf5c383a2ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e379abf5c383a2ba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e379abf5c383a2ba)]
    #[bench::space_run(args = (8usize), setup = setup_native_e379abf5c383a2ba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e379abf5c383a2ba)]
    #[bench::alternating(args = (10usize), setup = setup_native_e379abf5c383a2ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e379abf5c383a2ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e379abf5c383a2ba)]
    fn native_e379abf5c383a2ba(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e379abf5c383a2ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e379abf5c383a2ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E379ABF5C383A2BA,
        GROUP_NAME,
        "count_rust_pattern_e379abf5c383a2ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e379abf5c383a2ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e379abf5c383a2ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e379abf5c383a2ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e379abf5c383a2ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e379abf5c383a2ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e379abf5c383a2ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e379abf5c383a2ba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e379abf5c383a2ba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e379abf5c383a2ba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e379abf5c383a2ba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e379abf5c383a2ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e379abf5c383a2ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e379abf5c383a2ba)]
    fn rust_e379abf5c383a2ba(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e379abf5c383a2ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e379abf5c383a2ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E379ABF5C383A2BA,
        GROUP_NAME,
        "count_rust_pattern_e379abf5c383a2ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e379abf5c383a2ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e379abf5c383a2ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e379abf5c383a2ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e379abf5c383a2ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e379abf5c383a2ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e379abf5c383a2ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e379abf5c383a2ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e379abf5c383a2ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e379abf5c383a2ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e379abf5c383a2ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e379abf5c383a2ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e379abf5c383a2ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e379abf5c383a2ba)]
    fn reference_e379abf5c383a2ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e379abf5c383a2ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_880f0a2bfd093531(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_880F0A2BFD093531,
        GROUP_NAME,
        "count_rust_const_0_0_9_880f0a2bfd093531"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_880f0a2bfd093531)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_880f0a2bfd093531)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_880f0a2bfd093531)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_880f0a2bfd093531)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_880f0a2bfd093531)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_880f0a2bfd093531)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_880f0a2bfd093531)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_880f0a2bfd093531)]
    #[bench::space_run(args = (8usize), setup = setup_rust_880f0a2bfd093531)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_880f0a2bfd093531)]
    #[bench::alternating(args = (10usize), setup = setup_rust_880f0a2bfd093531)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_880f0a2bfd093531)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_880f0a2bfd093531)]
    fn rust_880f0a2bfd093531(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_880f0a2bfd093531"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_880f0a2bfd093531(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_880F0A2BFD093531,
        GROUP_NAME,
        "count_rust_const_0_0_9_880f0a2bfd093531"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_880f0a2bfd093531)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_880f0a2bfd093531)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_880f0a2bfd093531)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_880f0a2bfd093531)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_880f0a2bfd093531)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_880f0a2bfd093531)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_880f0a2bfd093531)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_880f0a2bfd093531)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_880f0a2bfd093531)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_880f0a2bfd093531)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_880f0a2bfd093531)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_880f0a2bfd093531)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_880f0a2bfd093531)]
    fn reference_880f0a2bfd093531(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_880f0a2bfd093531"
        );
        std::hint::black_box(result)
    }
    fn setup_native_223fac502d38f8e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_223FAC502D38F8E5,
        GROUP_NAME,
        "count_java_0_9_0_9_223fac502d38f8e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_223fac502d38f8e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_223fac502d38f8e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_223fac502d38f8e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_223fac502d38f8e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_223fac502d38f8e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_223fac502d38f8e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_223fac502d38f8e5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_223fac502d38f8e5)]
    #[bench::space_run(args = (8usize), setup = setup_native_223fac502d38f8e5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_223fac502d38f8e5)]
    #[bench::alternating(args = (10usize), setup = setup_native_223fac502d38f8e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_223fac502d38f8e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_223fac502d38f8e5)]
    fn native_223fac502d38f8e5(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_223fac502d38f8e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_223fac502d38f8e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_223FAC502D38F8E5,
        GROUP_NAME,
        "count_rust_0_9_0_9_223fac502d38f8e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_223fac502d38f8e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_223fac502d38f8e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_223fac502d38f8e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_223fac502d38f8e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_223fac502d38f8e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_223fac502d38f8e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_223fac502d38f8e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_223fac502d38f8e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_223fac502d38f8e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_223fac502d38f8e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_223fac502d38f8e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_223fac502d38f8e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_223fac502d38f8e5)]
    fn rust_223fac502d38f8e5(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_223fac502d38f8e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_223fac502d38f8e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_223FAC502D38F8E5,
        GROUP_NAME,
        "count_rust_0_9_0_9_223fac502d38f8e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_223fac502d38f8e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_223fac502d38f8e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_223fac502d38f8e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_223fac502d38f8e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_223fac502d38f8e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_223fac502d38f8e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_223fac502d38f8e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_223fac502d38f8e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_223fac502d38f8e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_223fac502d38f8e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_223fac502d38f8e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_223fac502d38f8e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_223fac502d38f8e5)]
    fn reference_223fac502d38f8e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_223fac502d38f8e5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9481241361f36d23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9481241361F36D23,
        GROUP_NAME,
        "count_java_nan_infinity_d_d_9481241361f36d23"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9481241361f36d23)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9481241361f36d23)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9481241361f36d23)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9481241361f36d23)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9481241361f36d23)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9481241361f36d23)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9481241361f36d23)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9481241361f36d23)]
    #[bench::space_run(args = (8usize), setup = setup_native_9481241361f36d23)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9481241361f36d23)]
    #[bench::alternating(args = (10usize), setup = setup_native_9481241361f36d23)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9481241361f36d23)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9481241361f36d23)]
    fn native_9481241361f36d23(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9481241361f36d23"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9481241361f36d23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9481241361F36D23,
        GROUP_NAME,
        "count_rust_nan_infinity_d_d_9481241361f36d23"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9481241361f36d23)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9481241361f36d23)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9481241361f36d23)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9481241361f36d23)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9481241361f36d23)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9481241361f36d23)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9481241361f36d23)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9481241361f36d23)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9481241361f36d23)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9481241361f36d23)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9481241361f36d23)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9481241361f36d23)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9481241361f36d23)]
    fn rust_9481241361f36d23(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9481241361f36d23"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9481241361f36d23(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9481241361F36D23,
        GROUP_NAME,
        "count_rust_nan_infinity_d_d_9481241361f36d23"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9481241361f36d23)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9481241361f36d23)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9481241361f36d23)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9481241361f36d23)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9481241361f36d23)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9481241361f36d23)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9481241361f36d23)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9481241361f36d23)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9481241361f36d23)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9481241361f36d23)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9481241361f36d23)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9481241361f36d23)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9481241361f36d23)]
    fn reference_9481241361f36d23(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9481241361f36d23"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_481306f6f8c0dcbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_481306F6F8C0DCBB,
        GROUP_NAME,
        "count_rust_pattern_481306f6f8c0dcbb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_481306f6f8c0dcbb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_481306f6f8c0dcbb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_481306f6f8c0dcbb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_481306f6f8c0dcbb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_481306f6f8c0dcbb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_481306f6f8c0dcbb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_481306f6f8c0dcbb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_481306f6f8c0dcbb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_481306f6f8c0dcbb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_481306f6f8c0dcbb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_481306f6f8c0dcbb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_481306f6f8c0dcbb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_481306f6f8c0dcbb)]
    fn rust_481306f6f8c0dcbb(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_481306f6f8c0dcbb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_481306f6f8c0dcbb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_481306F6F8C0DCBB,
        GROUP_NAME,
        "count_rust_pattern_481306f6f8c0dcbb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_481306f6f8c0dcbb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_481306f6f8c0dcbb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_481306f6f8c0dcbb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_481306f6f8c0dcbb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_481306f6f8c0dcbb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_481306f6f8c0dcbb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_481306f6f8c0dcbb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_481306f6f8c0dcbb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_481306f6f8c0dcbb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_481306f6f8c0dcbb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_481306f6f8c0dcbb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_481306f6f8c0dcbb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_481306f6f8c0dcbb)]
    fn reference_481306f6f8c0dcbb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_481306f6f8c0dcbb"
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
                criterion::BenchmarkId::new(NATIVE_7BF5E05B77B688B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7bf5e05b77b688b3(regime);
                    bencher.iter(|| native_7bf5e05b77b688b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7BF5E05B77B688B3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7bf5e05b77b688b3(regime);
                    bencher.iter(|| rust_7bf5e05b77b688b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7BF5E05B77B688B3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7bf5e05b77b688b3(regime);
                    bencher.iter(|| reference_7bf5e05b77b688b3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_20CD33CF7299F3B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_20cd33cf7299f3b5(regime);
                    bencher.iter(|| native_20cd33cf7299f3b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20CD33CF7299F3B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20cd33cf7299f3b5(regime);
                    bencher.iter(|| rust_20cd33cf7299f3b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20CD33CF7299F3B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20cd33cf7299f3b5(regime);
                    bencher.iter(|| reference_20cd33cf7299f3b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FE433B181C2A113F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fe433b181c2a113f(regime);
                    bencher.iter(|| native_fe433b181c2a113f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE433B181C2A113F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe433b181c2a113f(regime);
                    bencher.iter(|| rust_fe433b181c2a113f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE433B181C2A113F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe433b181c2a113f(regime);
                    bencher.iter(|| reference_fe433b181c2a113f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2A767DC7B49ED22F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2a767dc7b49ed22f(regime);
                    bencher.iter(|| native_2a767dc7b49ed22f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2A767DC7B49ED22F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2a767dc7b49ed22f(regime);
                    bencher.iter(|| rust_2a767dc7b49ed22f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2A767DC7B49ED22F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2a767dc7b49ed22f(regime);
                    bencher.iter(|| reference_2a767dc7b49ed22f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E379ABF5C383A2BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e379abf5c383a2ba(regime);
                    bencher.iter(|| native_e379abf5c383a2ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E379ABF5C383A2BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e379abf5c383a2ba(regime);
                    bencher.iter(|| rust_e379abf5c383a2ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E379ABF5C383A2BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e379abf5c383a2ba(regime);
                    bencher.iter(|| reference_e379abf5c383a2ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_880F0A2BFD093531.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_880f0a2bfd093531(regime);
                    bencher.iter(|| rust_880f0a2bfd093531(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_880F0A2BFD093531.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_880f0a2bfd093531(regime);
                    bencher.iter(|| reference_880f0a2bfd093531(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_223FAC502D38F8E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_223fac502d38f8e5(regime);
                    bencher.iter(|| native_223fac502d38f8e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_223FAC502D38F8E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_223fac502d38f8e5(regime);
                    bencher.iter(|| rust_223fac502d38f8e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_223FAC502D38F8E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_223fac502d38f8e5(regime);
                    bencher.iter(|| reference_223fac502d38f8e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9481241361F36D23.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9481241361f36d23(regime);
                    bencher.iter(|| native_9481241361f36d23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9481241361F36D23.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9481241361f36d23(regime);
                    bencher.iter(|| rust_9481241361f36d23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9481241361F36D23.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9481241361f36d23(regime);
                    bencher.iter(|| reference_9481241361f36d23(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_481306F6F8C0DCBB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_481306f6f8c0dcbb(regime);
                    bencher.iter(|| rust_481306f6f8c0dcbb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_481306F6F8C0DCBB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_481306f6f8c0dcbb(regime);
                    bencher.iter(|| reference_481306f6f8c0dcbb(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_7BF5E05B77B688B3 , RUST_7BF5E05B77B688B3 , REFERENCE_7BF5E05B77B688B3 , NATIVE_20CD33CF7299F3B5 , RUST_20CD33CF7299F3B5 , REFERENCE_20CD33CF7299F3B5 , NATIVE_FE433B181C2A113F , RUST_FE433B181C2A113F , REFERENCE_FE433B181C2A113F , NATIVE_2A767DC7B49ED22F , RUST_2A767DC7B49ED22F , REFERENCE_2A767DC7B49ED22F , NATIVE_E379ABF5C383A2BA , RUST_E379ABF5C383A2BA , REFERENCE_E379ABF5C383A2BA , RUST_880F0A2BFD093531 , REFERENCE_880F0A2BFD093531 , NATIVE_223FAC502D38F8E5 , RUST_223FAC502D38F8E5 , REFERENCE_223FAC502D38F8E5 , NATIVE_9481241361F36D23 , RUST_9481241361F36D23 , REFERENCE_9481241361F36D23 , RUST_481306F6F8C0DCBB , REFERENCE_481306F6F8C0DCBB] , } , } ,);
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
