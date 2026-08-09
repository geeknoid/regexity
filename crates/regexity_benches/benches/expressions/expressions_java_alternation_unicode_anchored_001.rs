//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_alternation_unicode_anchored_001";
regexity::regex!(Native0, "/?set ([^ ]*)($| .*)", dialect = Java);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "/?set ([^ ]*)($| .*)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "-(\\d+(\\.|$))", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "-(\\d+(\\.|$))", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "%([^a-fA-F0-9]|[a-fA-F0-9]$|$|[a-fA-F0-9][^a-fA-F0-9])",
    dialect = Java
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "%([^a-fA-F0-9]|[a-fA-F0-9]$|$|[a-fA-F0-9][^a-fA-F0-9])",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "/\\*{2,}\\s*@(\\p{Alpha}+)(\\s|$)", dialect = Java);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "/\\*{2,}\\s*@(\\p{Alpha}+)(\\s|$)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(^org\\.eclipse\\.sisu:.*)|(.*:guice:.*)|(.*:javax.inject:.*)|(.*:javax.annotation-api:.*)|(.*:aopalliance:.*)",
    dialect = Java
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(^org\\.eclipse\\.sisu:.*)|(.*:guice:.*)|(.*:javax.inject:.*)|(.*:javax.annotation-api:.*)|(.*:aopalliance:.*)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^_|_$|__|[a-zA-Z]_[a-zA-Z]|[a-zA-Z]_\\d|\\d_[a-zA-Z]",
    dialect = Java
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^_|_$|__|[a-zA-Z]_[a-zA-Z]|[a-zA-Z]_\\d|\\d_[a-zA-Z]",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^_|_$|__|[a-zA-Z]_\\d|\\d_[a-zA-Z]",
    dialect = Java
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^_|_$|__|[a-zA-Z]_\\d|\\d_[a-zA-Z]", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(?:^/kubepods[\\S]*/pod([^/]+)$)|(?:kubepods[^/]*-pod([^/]+)\\.slice)",
    dialect = Java
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(?:^/kubepods[\\S]*/pod([^/]+)$)|(?:kubepods[^/]*-pod([^/]+)\\.slice)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "- ([^ :]+):([^:]+):([^ ]+)($| )|.*bundles \"([^:]+):([^:]+):([^\"]+)\".*",
    dialect = Java
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "- ([^ :]+):([^:]+):([^ ]+)($| )|.*bundles \"([^:]+):([^:]+):([^\"]+)\".*",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
static ENTRIES: [support::Entry; 9usize] = [
    support::Entry {
        local: 0usize,
        index: 3590usize,
        id: "731b493a5463f1b1",
        pattern: "/?set ([^ ]*)($| .*)",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.jshell/share/classes/jdk/internal/jshell/tool/JShellTool.java",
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
        index: 3302usize,
        id: "1dfa047db8f724eb",
        pattern: "-(\\d+(\\.|$))",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.base/share/classes/jdk/internal/module/ModulePath.java",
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
        index: 365usize,
        id: "1d0b9b3b14a501a7",
        pattern: "%([^a-fA-F0-9]|[a-fA-F0-9]$|$|[a-fA-F0-9][^a-fA-F0-9])",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/common/src/main/java/org/keycloak/common/util/Encode.java",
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
        index: 3607usize,
        id: "928433d91b41a7ab",
        pattern: "/\\*{2,}\\s*@(\\p{Alpha}+)(\\s|$)",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/javadoc/utils/BlockTagUtil.java",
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
        index: 2924usize,
        id: "d58bd2c188283f02",
        pattern: "(^org\\.eclipse\\.sisu:.*)|(.*:guice:.*)|(.*:javax.inject:.*)|(.*:javax.annotation-api:.*)|(.*:aopalliance:.*)",
        engine: "Java Pattern",
        url: "https://github.com/apache/maven/blob/fc2cca364d269d77df24aea14ffcd92eba1105ad/src/graph/ReactorGraph.java",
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
        index: 12362usize,
        id: "296875cba1963a68",
        pattern: "^_|_$|__|[a-zA-Z]_[a-zA-Z]|[a-zA-Z]_\\d|\\d_[a-zA-Z]",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/naming/GoogleMethodNameCheck.java",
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
        index: 12363usize,
        id: "a85820e3d7a04a29",
        pattern: "^_|_$|__|[a-zA-Z]_\\d|\\d_[a-zA-Z]",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/naming/GoogleMethodNameCheck.java",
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
        index: 1029usize,
        id: "d85e3301be81198c",
        pattern: "(?:^/kubepods[\\S]*/pod([^/]+)$)|(?:kubepods[^/]*-pod([^/]+)\\.slice)",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/modules/apm/src/main/java/org/elasticsearch/telemetry/apm/internal/export/otelsdk/OtelSdkResource.java",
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
        index: 3289usize,
        id: "e62d5fd1cd3ba5c6",
        pattern: "- ([^ :]+):([^:]+):([^ ]+)($| )|.*bundles \"([^:]+):([^:]+):([^\"]+)\".*",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/tools/ci/flink-ci-tools/src/main/java/org/apache/flink/tools/ci/licensecheck/NoticeFileChecker.java",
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
    fn setup_native_731b493a5463f1b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_731B493A5463F1B1, GROUP_NAME, "count_java_set_731b493a5463f1b1")]
    #[bench::empty(args = (0usize), setup = setup_native_731b493a5463f1b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_731b493a5463f1b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_731b493a5463f1b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_731b493a5463f1b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_731b493a5463f1b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_731b493a5463f1b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_731b493a5463f1b1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_731b493a5463f1b1)]
    #[bench::space_run(args = (8usize), setup = setup_native_731b493a5463f1b1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_731b493a5463f1b1)]
    #[bench::alternating(args = (10usize), setup = setup_native_731b493a5463f1b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_731b493a5463f1b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_731b493a5463f1b1)]
    fn native_731b493a5463f1b1(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_731b493a5463f1b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_731b493a5463f1b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_731B493A5463F1B1, GROUP_NAME, "count_rust_set_731b493a5463f1b1")]
    #[bench::empty(args = (0usize), setup = setup_rust_731b493a5463f1b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_731b493a5463f1b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_731b493a5463f1b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_731b493a5463f1b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_731b493a5463f1b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_731b493a5463f1b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_731b493a5463f1b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_731b493a5463f1b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_731b493a5463f1b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_731b493a5463f1b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_731b493a5463f1b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_731b493a5463f1b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_731b493a5463f1b1)]
    fn rust_731b493a5463f1b1(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_731b493a5463f1b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_731b493a5463f1b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_731B493A5463F1B1,
        GROUP_NAME,
        "count_rust_set_731b493a5463f1b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_731b493a5463f1b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_731b493a5463f1b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_731b493a5463f1b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_731b493a5463f1b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_731b493a5463f1b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_731b493a5463f1b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_731b493a5463f1b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_731b493a5463f1b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_731b493a5463f1b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_731b493a5463f1b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_731b493a5463f1b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_731b493a5463f1b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_731b493a5463f1b1)]
    fn reference_731b493a5463f1b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_731b493a5463f1b1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1dfa047db8f724eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_1DFA047DB8F724EB, GROUP_NAME, "count_java_d_1dfa047db8f724eb")]
    #[bench::empty(args = (0usize), setup = setup_native_1dfa047db8f724eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1dfa047db8f724eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1dfa047db8f724eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1dfa047db8f724eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1dfa047db8f724eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1dfa047db8f724eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1dfa047db8f724eb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1dfa047db8f724eb)]
    #[bench::space_run(args = (8usize), setup = setup_native_1dfa047db8f724eb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1dfa047db8f724eb)]
    #[bench::alternating(args = (10usize), setup = setup_native_1dfa047db8f724eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1dfa047db8f724eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1dfa047db8f724eb)]
    fn native_1dfa047db8f724eb(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1dfa047db8f724eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1dfa047db8f724eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1DFA047DB8F724EB, GROUP_NAME, "count_rust_d_1dfa047db8f724eb")]
    #[bench::empty(args = (0usize), setup = setup_rust_1dfa047db8f724eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1dfa047db8f724eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1dfa047db8f724eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1dfa047db8f724eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1dfa047db8f724eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1dfa047db8f724eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1dfa047db8f724eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1dfa047db8f724eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1dfa047db8f724eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1dfa047db8f724eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1dfa047db8f724eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1dfa047db8f724eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1dfa047db8f724eb)]
    fn rust_1dfa047db8f724eb(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1dfa047db8f724eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1dfa047db8f724eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1DFA047DB8F724EB,
        GROUP_NAME,
        "count_rust_d_1dfa047db8f724eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1dfa047db8f724eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1dfa047db8f724eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1dfa047db8f724eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1dfa047db8f724eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1dfa047db8f724eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1dfa047db8f724eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1dfa047db8f724eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1dfa047db8f724eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1dfa047db8f724eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1dfa047db8f724eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1dfa047db8f724eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1dfa047db8f724eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1dfa047db8f724eb)]
    fn reference_1dfa047db8f724eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1dfa047db8f724eb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1d0b9b3b14a501a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1D0B9B3B14A501A7,
        GROUP_NAME,
        "count_java_a_fa_f0_9_1d0b9b3b14a501a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1d0b9b3b14a501a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1d0b9b3b14a501a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1d0b9b3b14a501a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1d0b9b3b14a501a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1d0b9b3b14a501a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1d0b9b3b14a501a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1d0b9b3b14a501a7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1d0b9b3b14a501a7)]
    #[bench::space_run(args = (8usize), setup = setup_native_1d0b9b3b14a501a7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1d0b9b3b14a501a7)]
    #[bench::alternating(args = (10usize), setup = setup_native_1d0b9b3b14a501a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1d0b9b3b14a501a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1d0b9b3b14a501a7)]
    fn native_1d0b9b3b14a501a7(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1d0b9b3b14a501a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1d0b9b3b14a501a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1D0B9B3B14A501A7,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_1d0b9b3b14a501a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1d0b9b3b14a501a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d0b9b3b14a501a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d0b9b3b14a501a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d0b9b3b14a501a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d0b9b3b14a501a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d0b9b3b14a501a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d0b9b3b14a501a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d0b9b3b14a501a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d0b9b3b14a501a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d0b9b3b14a501a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d0b9b3b14a501a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d0b9b3b14a501a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d0b9b3b14a501a7)]
    fn rust_1d0b9b3b14a501a7(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d0b9b3b14a501a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d0b9b3b14a501a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D0B9B3B14A501A7,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_1d0b9b3b14a501a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d0b9b3b14a501a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d0b9b3b14a501a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d0b9b3b14a501a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d0b9b3b14a501a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d0b9b3b14a501a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d0b9b3b14a501a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d0b9b3b14a501a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d0b9b3b14a501a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d0b9b3b14a501a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d0b9b3b14a501a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d0b9b3b14a501a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d0b9b3b14a501a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d0b9b3b14a501a7)]
    fn reference_1d0b9b3b14a501a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d0b9b3b14a501a7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_928433d91b41a7ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_928433D91B41A7AB,
        GROUP_NAME,
        "count_java_2_s_p_alpha_928433d91b41a7ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_928433d91b41a7ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_928433d91b41a7ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_928433d91b41a7ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_928433d91b41a7ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_928433d91b41a7ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_928433d91b41a7ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_928433d91b41a7ab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_928433d91b41a7ab)]
    #[bench::space_run(args = (8usize), setup = setup_native_928433d91b41a7ab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_928433d91b41a7ab)]
    #[bench::alternating(args = (10usize), setup = setup_native_928433d91b41a7ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_928433d91b41a7ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_928433d91b41a7ab)]
    fn native_928433d91b41a7ab(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_928433d91b41a7ab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_928433d91b41a7ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_928433D91B41A7AB,
        GROUP_NAME,
        "count_rust_2_s_p_alpha_928433d91b41a7ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_928433d91b41a7ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_928433d91b41a7ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_928433d91b41a7ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_928433d91b41a7ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_928433d91b41a7ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_928433d91b41a7ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_928433d91b41a7ab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_928433d91b41a7ab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_928433d91b41a7ab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_928433d91b41a7ab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_928433d91b41a7ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_928433d91b41a7ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_928433d91b41a7ab)]
    fn rust_928433d91b41a7ab(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_928433d91b41a7ab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_928433d91b41a7ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_928433D91B41A7AB,
        GROUP_NAME,
        "count_rust_2_s_p_alpha_928433d91b41a7ab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_928433d91b41a7ab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_928433d91b41a7ab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_928433d91b41a7ab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_928433d91b41a7ab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_928433d91b41a7ab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_928433d91b41a7ab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_928433d91b41a7ab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_928433d91b41a7ab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_928433d91b41a7ab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_928433d91b41a7ab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_928433d91b41a7ab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_928433d91b41a7ab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_928433d91b41a7ab)]
    fn reference_928433d91b41a7ab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_928433d91b41a7ab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d58bd2c188283f02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D58BD2C188283F02,
        GROUP_NAME,
        "count_java_org_eclipse_sisu_guice_d58bd2c188283f02"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d58bd2c188283f02)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d58bd2c188283f02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d58bd2c188283f02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d58bd2c188283f02)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d58bd2c188283f02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d58bd2c188283f02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d58bd2c188283f02)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d58bd2c188283f02)]
    #[bench::space_run(args = (8usize), setup = setup_native_d58bd2c188283f02)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d58bd2c188283f02)]
    #[bench::alternating(args = (10usize), setup = setup_native_d58bd2c188283f02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d58bd2c188283f02)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d58bd2c188283f02)]
    fn native_d58bd2c188283f02(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d58bd2c188283f02"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d58bd2c188283f02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D58BD2C188283F02,
        GROUP_NAME,
        "count_rust_org_eclipse_sisu_guice_d58bd2c188283f02"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d58bd2c188283f02)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d58bd2c188283f02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d58bd2c188283f02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d58bd2c188283f02)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d58bd2c188283f02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d58bd2c188283f02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d58bd2c188283f02)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d58bd2c188283f02)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d58bd2c188283f02)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d58bd2c188283f02)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d58bd2c188283f02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d58bd2c188283f02)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d58bd2c188283f02)]
    fn rust_d58bd2c188283f02(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d58bd2c188283f02"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d58bd2c188283f02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D58BD2C188283F02,
        GROUP_NAME,
        "count_rust_org_eclipse_sisu_guice_d58bd2c188283f02"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d58bd2c188283f02)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d58bd2c188283f02)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d58bd2c188283f02)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d58bd2c188283f02)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d58bd2c188283f02)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d58bd2c188283f02)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d58bd2c188283f02)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d58bd2c188283f02)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d58bd2c188283f02)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d58bd2c188283f02)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d58bd2c188283f02)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d58bd2c188283f02)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d58bd2c188283f02)]
    fn reference_d58bd2c188283f02(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d58bd2c188283f02"
        );
        std::hint::black_box(result)
    }
    fn setup_native_296875cba1963a68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_296875CBA1963A68,
        GROUP_NAME,
        "count_java_a_za_z_a_296875cba1963a68"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_296875cba1963a68)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_296875cba1963a68)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_296875cba1963a68)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_296875cba1963a68)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_296875cba1963a68)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_296875cba1963a68)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_296875cba1963a68)]
    #[bench::zero_run(args = (7usize), setup = setup_native_296875cba1963a68)]
    #[bench::space_run(args = (8usize), setup = setup_native_296875cba1963a68)]
    #[bench::newline_run(args = (9usize), setup = setup_native_296875cba1963a68)]
    #[bench::alternating(args = (10usize), setup = setup_native_296875cba1963a68)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_296875cba1963a68)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_296875cba1963a68)]
    fn native_296875cba1963a68(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_296875cba1963a68"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_296875cba1963a68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_296875CBA1963A68,
        GROUP_NAME,
        "count_rust_a_za_z_a_296875cba1963a68"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_296875cba1963a68)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_296875cba1963a68)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_296875cba1963a68)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_296875cba1963a68)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_296875cba1963a68)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_296875cba1963a68)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_296875cba1963a68)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_296875cba1963a68)]
    #[bench::space_run(args = (8usize), setup = setup_rust_296875cba1963a68)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_296875cba1963a68)]
    #[bench::alternating(args = (10usize), setup = setup_rust_296875cba1963a68)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_296875cba1963a68)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_296875cba1963a68)]
    fn rust_296875cba1963a68(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_296875cba1963a68"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_296875cba1963a68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_296875CBA1963A68,
        GROUP_NAME,
        "count_rust_a_za_z_a_296875cba1963a68"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_296875cba1963a68)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_296875cba1963a68)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_296875cba1963a68)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_296875cba1963a68)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_296875cba1963a68)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_296875cba1963a68)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_296875cba1963a68)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_296875cba1963a68)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_296875cba1963a68)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_296875cba1963a68)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_296875cba1963a68)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_296875cba1963a68)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_296875cba1963a68)]
    fn reference_296875cba1963a68(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_296875cba1963a68"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a85820e3d7a04a29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A85820E3D7A04A29,
        GROUP_NAME,
        "count_java_a_za_z_d_a85820e3d7a04a29"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a85820e3d7a04a29)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a85820e3d7a04a29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a85820e3d7a04a29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a85820e3d7a04a29)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a85820e3d7a04a29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a85820e3d7a04a29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a85820e3d7a04a29)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a85820e3d7a04a29)]
    #[bench::space_run(args = (8usize), setup = setup_native_a85820e3d7a04a29)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a85820e3d7a04a29)]
    #[bench::alternating(args = (10usize), setup = setup_native_a85820e3d7a04a29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a85820e3d7a04a29)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a85820e3d7a04a29)]
    fn native_a85820e3d7a04a29(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a85820e3d7a04a29"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a85820e3d7a04a29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A85820E3D7A04A29,
        GROUP_NAME,
        "count_rust_a_za_z_d_a85820e3d7a04a29"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a85820e3d7a04a29)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a85820e3d7a04a29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a85820e3d7a04a29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a85820e3d7a04a29)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a85820e3d7a04a29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a85820e3d7a04a29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a85820e3d7a04a29)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a85820e3d7a04a29)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a85820e3d7a04a29)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a85820e3d7a04a29)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a85820e3d7a04a29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a85820e3d7a04a29)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a85820e3d7a04a29)]
    fn rust_a85820e3d7a04a29(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a85820e3d7a04a29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a85820e3d7a04a29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A85820E3D7A04A29,
        GROUP_NAME,
        "count_rust_a_za_z_d_a85820e3d7a04a29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a85820e3d7a04a29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a85820e3d7a04a29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a85820e3d7a04a29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a85820e3d7a04a29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a85820e3d7a04a29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a85820e3d7a04a29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a85820e3d7a04a29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a85820e3d7a04a29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a85820e3d7a04a29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a85820e3d7a04a29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a85820e3d7a04a29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a85820e3d7a04a29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a85820e3d7a04a29)]
    fn reference_a85820e3d7a04a29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a85820e3d7a04a29"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d85e3301be81198c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D85E3301BE81198C,
        GROUP_NAME,
        "count_java_kubepods_s_pod_kubepods_d85e3301be81198c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d85e3301be81198c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d85e3301be81198c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d85e3301be81198c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d85e3301be81198c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d85e3301be81198c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d85e3301be81198c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d85e3301be81198c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d85e3301be81198c)]
    #[bench::space_run(args = (8usize), setup = setup_native_d85e3301be81198c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d85e3301be81198c)]
    #[bench::alternating(args = (10usize), setup = setup_native_d85e3301be81198c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d85e3301be81198c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d85e3301be81198c)]
    fn native_d85e3301be81198c(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d85e3301be81198c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d85e3301be81198c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D85E3301BE81198C,
        GROUP_NAME,
        "count_rust_kubepods_s_pod_kubepods_d85e3301be81198c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d85e3301be81198c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d85e3301be81198c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d85e3301be81198c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d85e3301be81198c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d85e3301be81198c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d85e3301be81198c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d85e3301be81198c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d85e3301be81198c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d85e3301be81198c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d85e3301be81198c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d85e3301be81198c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d85e3301be81198c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d85e3301be81198c)]
    fn rust_d85e3301be81198c(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d85e3301be81198c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d85e3301be81198c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D85E3301BE81198C,
        GROUP_NAME,
        "count_rust_kubepods_s_pod_kubepods_d85e3301be81198c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d85e3301be81198c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d85e3301be81198c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d85e3301be81198c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d85e3301be81198c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d85e3301be81198c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d85e3301be81198c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d85e3301be81198c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d85e3301be81198c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d85e3301be81198c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d85e3301be81198c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d85e3301be81198c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d85e3301be81198c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d85e3301be81198c)]
    fn reference_d85e3301be81198c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d85e3301be81198c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e62d5fd1cd3ba5c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E62D5FD1CD3BA5C6,
        GROUP_NAME,
        "count_java_bundles_e62d5fd1cd3ba5c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e62d5fd1cd3ba5c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e62d5fd1cd3ba5c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e62d5fd1cd3ba5c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e62d5fd1cd3ba5c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e62d5fd1cd3ba5c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e62d5fd1cd3ba5c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e62d5fd1cd3ba5c6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e62d5fd1cd3ba5c6)]
    #[bench::space_run(args = (8usize), setup = setup_native_e62d5fd1cd3ba5c6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e62d5fd1cd3ba5c6)]
    #[bench::alternating(args = (10usize), setup = setup_native_e62d5fd1cd3ba5c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e62d5fd1cd3ba5c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e62d5fd1cd3ba5c6)]
    fn native_e62d5fd1cd3ba5c6(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e62d5fd1cd3ba5c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e62d5fd1cd3ba5c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E62D5FD1CD3BA5C6,
        GROUP_NAME,
        "count_rust_bundles_e62d5fd1cd3ba5c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e62d5fd1cd3ba5c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e62d5fd1cd3ba5c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e62d5fd1cd3ba5c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e62d5fd1cd3ba5c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e62d5fd1cd3ba5c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e62d5fd1cd3ba5c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e62d5fd1cd3ba5c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e62d5fd1cd3ba5c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e62d5fd1cd3ba5c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e62d5fd1cd3ba5c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e62d5fd1cd3ba5c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e62d5fd1cd3ba5c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e62d5fd1cd3ba5c6)]
    fn rust_e62d5fd1cd3ba5c6(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e62d5fd1cd3ba5c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e62d5fd1cd3ba5c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E62D5FD1CD3BA5C6,
        GROUP_NAME,
        "count_rust_bundles_e62d5fd1cd3ba5c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e62d5fd1cd3ba5c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e62d5fd1cd3ba5c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e62d5fd1cd3ba5c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e62d5fd1cd3ba5c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e62d5fd1cd3ba5c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e62d5fd1cd3ba5c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e62d5fd1cd3ba5c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e62d5fd1cd3ba5c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e62d5fd1cd3ba5c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e62d5fd1cd3ba5c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e62d5fd1cd3ba5c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e62d5fd1cd3ba5c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e62d5fd1cd3ba5c6)]
    fn reference_e62d5fd1cd3ba5c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e62d5fd1cd3ba5c6"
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
                criterion::BenchmarkId::new(NATIVE_731B493A5463F1B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_731b493a5463f1b1(regime);
                    bencher.iter(|| native_731b493a5463f1b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_731B493A5463F1B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_731b493a5463f1b1(regime);
                    bencher.iter(|| rust_731b493a5463f1b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_731B493A5463F1B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_731b493a5463f1b1(regime);
                    bencher.iter(|| reference_731b493a5463f1b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1DFA047DB8F724EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1dfa047db8f724eb(regime);
                    bencher.iter(|| native_1dfa047db8f724eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1DFA047DB8F724EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1dfa047db8f724eb(regime);
                    bencher.iter(|| rust_1dfa047db8f724eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1DFA047DB8F724EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1dfa047db8f724eb(regime);
                    bencher.iter(|| reference_1dfa047db8f724eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1D0B9B3B14A501A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1d0b9b3b14a501a7(regime);
                    bencher.iter(|| native_1d0b9b3b14a501a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1D0B9B3B14A501A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d0b9b3b14a501a7(regime);
                    bencher.iter(|| rust_1d0b9b3b14a501a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D0B9B3B14A501A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d0b9b3b14a501a7(regime);
                    bencher.iter(|| reference_1d0b9b3b14a501a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_928433D91B41A7AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_928433d91b41a7ab(regime);
                    bencher.iter(|| native_928433d91b41a7ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_928433D91B41A7AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_928433d91b41a7ab(regime);
                    bencher.iter(|| rust_928433d91b41a7ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_928433D91B41A7AB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_928433d91b41a7ab(regime);
                    bencher.iter(|| reference_928433d91b41a7ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D58BD2C188283F02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d58bd2c188283f02(regime);
                    bencher.iter(|| native_d58bd2c188283f02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D58BD2C188283F02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d58bd2c188283f02(regime);
                    bencher.iter(|| rust_d58bd2c188283f02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D58BD2C188283F02.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d58bd2c188283f02(regime);
                    bencher.iter(|| reference_d58bd2c188283f02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_296875CBA1963A68.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_296875cba1963a68(regime);
                    bencher.iter(|| native_296875cba1963a68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_296875CBA1963A68.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_296875cba1963a68(regime);
                    bencher.iter(|| rust_296875cba1963a68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_296875CBA1963A68.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_296875cba1963a68(regime);
                    bencher.iter(|| reference_296875cba1963a68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A85820E3D7A04A29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a85820e3d7a04a29(regime);
                    bencher.iter(|| native_a85820e3d7a04a29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A85820E3D7A04A29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a85820e3d7a04a29(regime);
                    bencher.iter(|| rust_a85820e3d7a04a29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A85820E3D7A04A29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a85820e3d7a04a29(regime);
                    bencher.iter(|| reference_a85820e3d7a04a29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D85E3301BE81198C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d85e3301be81198c(regime);
                    bencher.iter(|| native_d85e3301be81198c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D85E3301BE81198C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d85e3301be81198c(regime);
                    bencher.iter(|| rust_d85e3301be81198c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D85E3301BE81198C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d85e3301be81198c(regime);
                    bencher.iter(|| reference_d85e3301be81198c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E62D5FD1CD3BA5C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e62d5fd1cd3ba5c6(regime);
                    bencher.iter(|| native_e62d5fd1cd3ba5c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E62D5FD1CD3BA5C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e62d5fd1cd3ba5c6(regime);
                    bencher.iter(|| rust_e62d5fd1cd3ba5c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E62D5FD1CD3BA5C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e62d5fd1cd3ba5c6(regime);
                    bencher.iter(|| reference_e62d5fd1cd3ba5c6(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_731B493A5463F1B1 , RUST_731B493A5463F1B1 , REFERENCE_731B493A5463F1B1 , NATIVE_1DFA047DB8F724EB , RUST_1DFA047DB8F724EB , REFERENCE_1DFA047DB8F724EB , NATIVE_1D0B9B3B14A501A7 , RUST_1D0B9B3B14A501A7 , REFERENCE_1D0B9B3B14A501A7 , NATIVE_928433D91B41A7AB , RUST_928433D91B41A7AB , REFERENCE_928433D91B41A7AB , NATIVE_D58BD2C188283F02 , RUST_D58BD2C188283F02 , REFERENCE_D58BD2C188283F02 , NATIVE_296875CBA1963A68 , RUST_296875CBA1963A68 , REFERENCE_296875CBA1963A68 , NATIVE_A85820E3D7A04A29 , RUST_A85820E3D7A04A29 , REFERENCE_A85820E3D7A04A29 , NATIVE_D85E3301BE81198C , RUST_D85E3301BE81198C , REFERENCE_D85E3301BE81198C , NATIVE_E62D5FD1CD3BA5C6 , RUST_E62D5FD1CD3BA5C6 , REFERENCE_E62D5FD1CD3BA5C6] , } , } ,);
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
