//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_literal_ascii_000";
regexity::regex!(
    Native0,
    "/\\* stats start \\*/\n\n/\\* stats end \\*/\n",
    dialect = Java
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "/\\* stats start \\*/\n\n/\\* stats end \\*/\n",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "ml\\.evaluate_data_frame", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "ml\\.evaluate_data_frame", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "at org[.]apache[.]cassandra[.]", dialect = Java);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "at org[.]apache[.]cassandra[.]", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "params\\._source", dialect = Java);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "params\\._source", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "com\\.datastax\\.driver\\.core\\.", dialect = Java);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "com\\.datastax\\.driver\\.core\\.", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\$\\$VERSION\\$\\$", dialect = Java);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\$\\$VERSION\\$\\$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\]\\]>", dialect = Java);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\]\\]>", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "class[$]", dialect = Java);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "class[$]", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "Export complete\\.", dialect = Java);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "Export complete\\.", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "quarkus\\.datasource\\.", dialect = Java);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "quarkus\\.datasource\\.", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
static ENTRIES: [support::Entry; 10usize] = [
    support::Entry {
        local: 0usize,
        index: 3601usize,
        id: "4c8c4d3b5170f960",
        pattern: "/\\* stats start \\*/\n\n/\\* stats end \\*/\n",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/tools/stress/src/org/apache/cassandra/stress/StressGraph.java",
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
        index: 13549usize,
        id: "628ecf764ac2cfac",
        pattern: "ml\\.evaluate_data_frame",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/ml/qa/ml-with-security/src/yamlRestTest/java/org/elasticsearch/smoketest/MlWithSecurityUserRoleIT.java",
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
        index: 13088usize,
        id: "6bcaa0198273031e",
        pattern: "at org[.]apache[.]cassandra[.]",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/db/ColumnFamilyStore.java",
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
        index: 13628usize,
        id: "7e246fd7eec9899f",
        pattern: "params\\._source",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/server/src/main/java/org/elasticsearch/action/admin/cluster/stats/MappingStats.java",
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
        index: 13155usize,
        id: "7eddf972930a37e5",
        pattern: "com\\.datastax\\.driver\\.core\\.",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/cql3/functions/JavaBasedUDFunction.java",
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
        index: 6291usize,
        id: "8763126e50bdf157",
        pattern: "\\$\\$VERSION\\$\\$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/distribution/downloads/src/main/java/CopyDependencies.java",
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
        index: 7560usize,
        id: "a13a972f717fe4b1",
        pattern: "\\]\\]>",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.internal.md/share/classes/jdk/internal/org/commonmark/internal/HtmlBlockParser.java",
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
        index: 13150usize,
        id: "c17c808a0fa47f5f",
        pattern: "class[$]",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/main/java/edu/umd/cs/findbugs/detect/UnreadFields.java",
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
        index: 4831usize,
        id: "c81d94648c0047d0",
        pattern: "Export complete\\.",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/svn4idea/src/org/jetbrains/idea/svn/commandLine/UpdateOutputLineConverter.java",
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
    support::Entry {
        local: 9usize,
        index: 13678usize,
        id: "e02ab873960ab830",
        pattern: "quarkus\\.datasource\\.",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/quarkus/runtime/src/main/java/org/keycloak/quarkus/runtime/configuration/mappers/DatabasePropertyMappers.java",
        dialect: "java",
        native: Some(native_count_9),
        rust: Some(rust_count_9),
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
    fn setup_rust_4c8c4d3b5170f960(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C8C4D3B5170F960,
        GROUP_NAME,
        "count_rust_stats_start_stats_end_4c8c4d3b5170f960"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c8c4d3b5170f960)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c8c4d3b5170f960)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c8c4d3b5170f960)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c8c4d3b5170f960)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c8c4d3b5170f960)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c8c4d3b5170f960)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c8c4d3b5170f960)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c8c4d3b5170f960)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c8c4d3b5170f960)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c8c4d3b5170f960)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c8c4d3b5170f960)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c8c4d3b5170f960)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c8c4d3b5170f960)]
    fn rust_4c8c4d3b5170f960(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c8c4d3b5170f960"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c8c4d3b5170f960(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C8C4D3B5170F960,
        GROUP_NAME,
        "count_rust_stats_start_stats_end_4c8c4d3b5170f960"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c8c4d3b5170f960)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c8c4d3b5170f960)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c8c4d3b5170f960)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c8c4d3b5170f960)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c8c4d3b5170f960)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c8c4d3b5170f960)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c8c4d3b5170f960)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c8c4d3b5170f960)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c8c4d3b5170f960)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c8c4d3b5170f960)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c8c4d3b5170f960)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c8c4d3b5170f960)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c8c4d3b5170f960)]
    fn reference_4c8c4d3b5170f960(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c8c4d3b5170f960"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_628ecf764ac2cfac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_628ECF764AC2CFAC,
        GROUP_NAME,
        "count_rust_ml_evaluate_data_frame_628ecf764ac2cfac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_628ecf764ac2cfac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_628ecf764ac2cfac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_628ecf764ac2cfac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_628ecf764ac2cfac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_628ecf764ac2cfac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_628ecf764ac2cfac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_628ecf764ac2cfac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_628ecf764ac2cfac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_628ecf764ac2cfac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_628ecf764ac2cfac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_628ecf764ac2cfac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_628ecf764ac2cfac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_628ecf764ac2cfac)]
    fn rust_628ecf764ac2cfac(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_628ecf764ac2cfac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_628ecf764ac2cfac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_628ECF764AC2CFAC,
        GROUP_NAME,
        "count_rust_ml_evaluate_data_frame_628ecf764ac2cfac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_628ecf764ac2cfac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_628ecf764ac2cfac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_628ecf764ac2cfac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_628ecf764ac2cfac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_628ecf764ac2cfac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_628ecf764ac2cfac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_628ecf764ac2cfac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_628ecf764ac2cfac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_628ecf764ac2cfac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_628ecf764ac2cfac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_628ecf764ac2cfac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_628ecf764ac2cfac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_628ecf764ac2cfac)]
    fn reference_628ecf764ac2cfac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_628ecf764ac2cfac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6bcaa0198273031e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6BCAA0198273031E,
        GROUP_NAME,
        "count_rust_at_org_apache_cassandra_6bcaa0198273031e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6bcaa0198273031e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6bcaa0198273031e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6bcaa0198273031e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6bcaa0198273031e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6bcaa0198273031e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6bcaa0198273031e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6bcaa0198273031e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6bcaa0198273031e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6bcaa0198273031e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6bcaa0198273031e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6bcaa0198273031e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6bcaa0198273031e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6bcaa0198273031e)]
    fn rust_6bcaa0198273031e(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6bcaa0198273031e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6bcaa0198273031e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BCAA0198273031E,
        GROUP_NAME,
        "count_rust_at_org_apache_cassandra_6bcaa0198273031e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6bcaa0198273031e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6bcaa0198273031e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6bcaa0198273031e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6bcaa0198273031e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6bcaa0198273031e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6bcaa0198273031e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6bcaa0198273031e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6bcaa0198273031e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6bcaa0198273031e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6bcaa0198273031e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6bcaa0198273031e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6bcaa0198273031e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6bcaa0198273031e)]
    fn reference_6bcaa0198273031e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6bcaa0198273031e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e246fd7eec9899f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7E246FD7EEC9899F,
        GROUP_NAME,
        "count_rust_params_source_7e246fd7eec9899f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7e246fd7eec9899f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e246fd7eec9899f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e246fd7eec9899f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e246fd7eec9899f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e246fd7eec9899f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e246fd7eec9899f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e246fd7eec9899f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e246fd7eec9899f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e246fd7eec9899f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e246fd7eec9899f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e246fd7eec9899f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e246fd7eec9899f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e246fd7eec9899f)]
    fn rust_7e246fd7eec9899f(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e246fd7eec9899f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e246fd7eec9899f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E246FD7EEC9899F,
        GROUP_NAME,
        "count_rust_params_source_7e246fd7eec9899f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e246fd7eec9899f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e246fd7eec9899f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e246fd7eec9899f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e246fd7eec9899f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e246fd7eec9899f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e246fd7eec9899f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e246fd7eec9899f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e246fd7eec9899f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e246fd7eec9899f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e246fd7eec9899f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e246fd7eec9899f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e246fd7eec9899f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e246fd7eec9899f)]
    fn reference_7e246fd7eec9899f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e246fd7eec9899f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7eddf972930a37e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7EDDF972930A37E5,
        GROUP_NAME,
        "count_rust_com_datastax_driver_core_7eddf972930a37e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7eddf972930a37e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7eddf972930a37e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7eddf972930a37e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7eddf972930a37e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7eddf972930a37e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7eddf972930a37e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7eddf972930a37e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7eddf972930a37e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7eddf972930a37e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7eddf972930a37e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7eddf972930a37e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7eddf972930a37e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7eddf972930a37e5)]
    fn rust_7eddf972930a37e5(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7eddf972930a37e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7eddf972930a37e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7EDDF972930A37E5,
        GROUP_NAME,
        "count_rust_com_datastax_driver_core_7eddf972930a37e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7eddf972930a37e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7eddf972930a37e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7eddf972930a37e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7eddf972930a37e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7eddf972930a37e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7eddf972930a37e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7eddf972930a37e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7eddf972930a37e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7eddf972930a37e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7eddf972930a37e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7eddf972930a37e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7eddf972930a37e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7eddf972930a37e5)]
    fn reference_7eddf972930a37e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7eddf972930a37e5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8763126e50bdf157(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8763126E50BDF157,
        GROUP_NAME,
        "count_rust_version_8763126e50bdf157"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8763126e50bdf157)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8763126e50bdf157)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8763126e50bdf157)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8763126e50bdf157)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8763126e50bdf157)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8763126e50bdf157)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8763126e50bdf157)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8763126e50bdf157)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8763126e50bdf157)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8763126e50bdf157)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8763126e50bdf157)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8763126e50bdf157)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8763126e50bdf157)]
    fn rust_8763126e50bdf157(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8763126e50bdf157"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8763126e50bdf157(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8763126E50BDF157,
        GROUP_NAME,
        "count_rust_version_8763126e50bdf157"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8763126e50bdf157)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8763126e50bdf157)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8763126e50bdf157)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8763126e50bdf157)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8763126e50bdf157)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8763126e50bdf157)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8763126e50bdf157)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8763126e50bdf157)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8763126e50bdf157)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8763126e50bdf157)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8763126e50bdf157)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8763126e50bdf157)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8763126e50bdf157)]
    fn reference_8763126e50bdf157(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8763126e50bdf157"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a13a972f717fe4b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A13A972F717FE4B1,
        GROUP_NAME,
        "count_rust_pattern_a13a972f717fe4b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a13a972f717fe4b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a13a972f717fe4b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a13a972f717fe4b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a13a972f717fe4b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a13a972f717fe4b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a13a972f717fe4b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a13a972f717fe4b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a13a972f717fe4b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a13a972f717fe4b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a13a972f717fe4b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a13a972f717fe4b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a13a972f717fe4b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a13a972f717fe4b1)]
    fn rust_a13a972f717fe4b1(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a13a972f717fe4b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a13a972f717fe4b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A13A972F717FE4B1,
        GROUP_NAME,
        "count_rust_pattern_a13a972f717fe4b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a13a972f717fe4b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a13a972f717fe4b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a13a972f717fe4b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a13a972f717fe4b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a13a972f717fe4b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a13a972f717fe4b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a13a972f717fe4b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a13a972f717fe4b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a13a972f717fe4b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a13a972f717fe4b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a13a972f717fe4b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a13a972f717fe4b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a13a972f717fe4b1)]
    fn reference_a13a972f717fe4b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a13a972f717fe4b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c17c808a0fa47f5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C17C808A0FA47F5F, GROUP_NAME, "count_rust_class_c17c808a0fa47f5f")]
    #[bench::empty(args = (0usize), setup = setup_rust_c17c808a0fa47f5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c17c808a0fa47f5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c17c808a0fa47f5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c17c808a0fa47f5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c17c808a0fa47f5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c17c808a0fa47f5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c17c808a0fa47f5f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c17c808a0fa47f5f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c17c808a0fa47f5f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c17c808a0fa47f5f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c17c808a0fa47f5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c17c808a0fa47f5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c17c808a0fa47f5f)]
    fn rust_c17c808a0fa47f5f(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c17c808a0fa47f5f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c17c808a0fa47f5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C17C808A0FA47F5F,
        GROUP_NAME,
        "count_rust_class_c17c808a0fa47f5f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c17c808a0fa47f5f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c17c808a0fa47f5f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c17c808a0fa47f5f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c17c808a0fa47f5f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c17c808a0fa47f5f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c17c808a0fa47f5f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c17c808a0fa47f5f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c17c808a0fa47f5f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c17c808a0fa47f5f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c17c808a0fa47f5f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c17c808a0fa47f5f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c17c808a0fa47f5f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c17c808a0fa47f5f)]
    fn reference_c17c808a0fa47f5f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c17c808a0fa47f5f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c81d94648c0047d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C81D94648C0047D0,
        GROUP_NAME,
        "count_rust_export_complete_c81d94648c0047d0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c81d94648c0047d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c81d94648c0047d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c81d94648c0047d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c81d94648c0047d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c81d94648c0047d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c81d94648c0047d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c81d94648c0047d0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c81d94648c0047d0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c81d94648c0047d0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c81d94648c0047d0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c81d94648c0047d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c81d94648c0047d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c81d94648c0047d0)]
    fn rust_c81d94648c0047d0(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c81d94648c0047d0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c81d94648c0047d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C81D94648C0047D0,
        GROUP_NAME,
        "count_rust_export_complete_c81d94648c0047d0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c81d94648c0047d0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c81d94648c0047d0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c81d94648c0047d0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c81d94648c0047d0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c81d94648c0047d0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c81d94648c0047d0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c81d94648c0047d0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c81d94648c0047d0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c81d94648c0047d0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c81d94648c0047d0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c81d94648c0047d0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c81d94648c0047d0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c81d94648c0047d0)]
    fn reference_c81d94648c0047d0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c81d94648c0047d0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e02ab873960ab830(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E02AB873960AB830,
        GROUP_NAME,
        "count_rust_quarkus_datasource_e02ab873960ab830"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e02ab873960ab830)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e02ab873960ab830)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e02ab873960ab830)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e02ab873960ab830)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e02ab873960ab830)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e02ab873960ab830)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e02ab873960ab830)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e02ab873960ab830)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e02ab873960ab830)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e02ab873960ab830)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e02ab873960ab830)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e02ab873960ab830)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e02ab873960ab830)]
    fn rust_e02ab873960ab830(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e02ab873960ab830"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e02ab873960ab830(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E02AB873960AB830,
        GROUP_NAME,
        "count_rust_quarkus_datasource_e02ab873960ab830"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e02ab873960ab830)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e02ab873960ab830)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e02ab873960ab830)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e02ab873960ab830)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e02ab873960ab830)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e02ab873960ab830)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e02ab873960ab830)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e02ab873960ab830)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e02ab873960ab830)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e02ab873960ab830)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e02ab873960ab830)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e02ab873960ab830)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e02ab873960ab830)]
    fn reference_e02ab873960ab830(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e02ab873960ab830"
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
                criterion::BenchmarkId::new(RUST_4C8C4D3B5170F960.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c8c4d3b5170f960(regime);
                    bencher.iter(|| rust_4c8c4d3b5170f960(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C8C4D3B5170F960.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c8c4d3b5170f960(regime);
                    bencher.iter(|| reference_4c8c4d3b5170f960(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_628ECF764AC2CFAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_628ecf764ac2cfac(regime);
                    bencher.iter(|| rust_628ecf764ac2cfac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_628ECF764AC2CFAC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_628ecf764ac2cfac(regime);
                    bencher.iter(|| reference_628ecf764ac2cfac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BCAA0198273031E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6bcaa0198273031e(regime);
                    bencher.iter(|| rust_6bcaa0198273031e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BCAA0198273031E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6bcaa0198273031e(regime);
                    bencher.iter(|| reference_6bcaa0198273031e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E246FD7EEC9899F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e246fd7eec9899f(regime);
                    bencher.iter(|| rust_7e246fd7eec9899f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E246FD7EEC9899F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e246fd7eec9899f(regime);
                    bencher.iter(|| reference_7e246fd7eec9899f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7EDDF972930A37E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7eddf972930a37e5(regime);
                    bencher.iter(|| rust_7eddf972930a37e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7EDDF972930A37E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7eddf972930a37e5(regime);
                    bencher.iter(|| reference_7eddf972930a37e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8763126E50BDF157.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8763126e50bdf157(regime);
                    bencher.iter(|| rust_8763126e50bdf157(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8763126E50BDF157.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8763126e50bdf157(regime);
                    bencher.iter(|| reference_8763126e50bdf157(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A13A972F717FE4B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a13a972f717fe4b1(regime);
                    bencher.iter(|| rust_a13a972f717fe4b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A13A972F717FE4B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a13a972f717fe4b1(regime);
                    bencher.iter(|| reference_a13a972f717fe4b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C17C808A0FA47F5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c17c808a0fa47f5f(regime);
                    bencher.iter(|| rust_c17c808a0fa47f5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C17C808A0FA47F5F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c17c808a0fa47f5f(regime);
                    bencher.iter(|| reference_c17c808a0fa47f5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C81D94648C0047D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c81d94648c0047d0(regime);
                    bencher.iter(|| rust_c81d94648c0047d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C81D94648C0047D0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c81d94648c0047d0(regime);
                    bencher.iter(|| reference_c81d94648c0047d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E02AB873960AB830.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e02ab873960ab830(regime);
                    bencher.iter(|| rust_e02ab873960ab830(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E02AB873960AB830.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e02ab873960ab830(regime);
                    bencher.iter(|| reference_e02ab873960ab830(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_4C8C4D3B5170F960 , REFERENCE_4C8C4D3B5170F960 , RUST_628ECF764AC2CFAC , REFERENCE_628ECF764AC2CFAC , RUST_6BCAA0198273031E , REFERENCE_6BCAA0198273031E , RUST_7E246FD7EEC9899F , REFERENCE_7E246FD7EEC9899F , RUST_7EDDF972930A37E5 , REFERENCE_7EDDF972930A37E5 , RUST_8763126E50BDF157 , REFERENCE_8763126E50BDF157 , RUST_A13A972F717FE4B1 , REFERENCE_A13A972F717FE4B1 , RUST_C17C808A0FA47F5F , REFERENCE_C17C808A0FA47F5F , RUST_C81D94648C0047D0 , REFERENCE_C81D94648C0047D0 , RUST_E02AB873960AB830 , REFERENCE_E02AB873960AB830] , } , } ,);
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
