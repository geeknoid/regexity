//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_alternation_ascii_anchored_000";
regexity::regex!(Native0, "(ForSt)([A-Z]|$)", dialect = Java);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(ForSt)([A-Z]|$)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(^| )-s ", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(^| )-s ", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(^| )-gs ", dialect = Java);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(^| )-gs ", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(/|%2[fF]|%5[cC]|\\\\)(%2[eE]|%252[eE]|\\.){2}(/|%2[fF]|%5[cC]|\\\\|;|%3[bB]|%09|%0[aAdD]|%00|$)",
    dialect = Java
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(/|%2[fF]|%5[cC]|\\\\)(%2[eE]|%252[eE]|\\.){2}(/|%2[fF]|%5[cC]|\\\\|;|%3[bB]|%09|%0[aAdD]|%00|$)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^(\\\\\\\\|(?:[A-Za-z]:)?[\\\\/])[\\\\/]*",
    dialect = Java
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^(\\\\\\\\|(?:[A-Za-z]:)?[\\\\/])[\\\\/]*",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^(java|javax)\\.", dialect = Java);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^(java|javax)\\.", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(^[\\(\\[<\"'])|([\\]\\)>\"']$)", dialect = Java);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(^[\\(\\[<\"'])|([\\]\\)>\"']$)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(/|%2[fF]|%5[cC]|\\\\)(%2[eE]|\\.){1,2}(/|%2[fF]|%5[cC]|\\\\)|(/|%2[fF]|%5[cC]|\\\\)(%2[eE]|\\.){1,2}$",
    dialect = Java
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(/|%2[fF]|%5[cC]|\\\\)(%2[eE]|\\.){1,2}(/|%2[fF]|%5[cC]|\\\\)|(/|%2[fF]|%5[cC]|\\\\)(%2[eE]|\\.){1,2}$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "\\.xml$|\\.xml\\.vm$|\\.xml\\.template$",
    dialect = Java
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "\\.xml$|\\.xml\\.vm$|\\.xml\\.template$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\n[ \\t]*(\\*)|^[ \\t]*(\\*)", dialect = Java);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\n[ \\t]*(\\*)|^[ \\t]*(\\*)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
static ENTRIES: [support::Entry; 10usize] = [
    support::Entry {
        local: 0usize,
        index: 1957usize,
        id: "8a63565b57de2521",
        pattern: "(ForSt)([A-Z]|$)",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-docs/src/main/java/org/apache/flink/docs/configuration/ConfigOptionsDocGenerator.java",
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
        index: 2927usize,
        id: "81e40833a9d6f3ae",
        pattern: "(^| )-s ",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/tasks/Maven.java",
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
        index: 2926usize,
        id: "e0cfdbc936a81635",
        pattern: "(^| )-gs ",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/tasks/Maven.java",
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
        index: 743usize,
        id: "4e38618e102f4e86",
        pattern: "(/|%2[fF]|%5[cC]|\\\\)(%2[eE]|%252[eE]|\\.){2}(/|%2[fF]|%5[cC]|\\\\|;|%3[bB]|%09|%0[aAdD]|%00|$)",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/protocol/oidc/utils/RedirectUtils.java",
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
        index: 9942usize,
        id: "d095833fbcfc5dc5",
        pattern: "^(\\\\\\\\|(?:[A-Za-z]:)?[\\\\/])[\\\\/]*",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/FilePath.java",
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
        index: 10215usize,
        id: "973a7d7ca03520ac",
        pattern: "^(java|javax)\\.",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/imports/CustomImportOrderCheck.java",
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
        index: 2900usize,
        id: "2671e12ec60f7b20",
        pattern: "(^[\\(\\[<\"'])|([\\]\\)>\"']$)",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/modules/ingest-common/src/main/java/org/elasticsearch/ingest/common/KeyValueProcessor.java",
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
        index: 744usize,
        id: "95d2c53b6f1c916a",
        pattern: "(/|%2[fF]|%5[cC]|\\\\)(%2[eE]|\\.){1,2}(/|%2[fF]|%5[cC]|\\\\)|(/|%2[fF]|%5[cC]|\\\\)(%2[eE]|\\.){1,2}$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/protocol/oauth2/cimd/clientpolicy/executor/AbstractClientIdMetadataDocumentExecutor.java",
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
        index: 6789usize,
        id: "6db0ab7ae7e3b4ed",
        pattern: "\\.xml$|\\.xml\\.vm$|\\.xml\\.template$",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/site/SearchIndexGenerator.java",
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
        index: 74usize,
        id: "930a8cbfb9e9fec7",
        pattern: "\n[ \\t]*(\\*)|^[ \\t]*(\\*)",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/javadoc/SummaryJavadocCheck.java",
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
    fn setup_native_8a63565b57de2521(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8A63565B57DE2521,
        GROUP_NAME,
        "count_java_forst_a_z_8a63565b57de2521"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8a63565b57de2521)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8a63565b57de2521)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8a63565b57de2521)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8a63565b57de2521)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8a63565b57de2521)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8a63565b57de2521)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8a63565b57de2521)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8a63565b57de2521)]
    #[bench::space_run(args = (8usize), setup = setup_native_8a63565b57de2521)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8a63565b57de2521)]
    #[bench::alternating(args = (10usize), setup = setup_native_8a63565b57de2521)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8a63565b57de2521)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8a63565b57de2521)]
    fn native_8a63565b57de2521(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8a63565b57de2521"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8a63565b57de2521(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8A63565B57DE2521,
        GROUP_NAME,
        "count_rust_forst_a_z_8a63565b57de2521"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8a63565b57de2521)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8a63565b57de2521)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8a63565b57de2521)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8a63565b57de2521)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8a63565b57de2521)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8a63565b57de2521)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8a63565b57de2521)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8a63565b57de2521)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8a63565b57de2521)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8a63565b57de2521)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8a63565b57de2521)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8a63565b57de2521)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8a63565b57de2521)]
    fn rust_8a63565b57de2521(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8a63565b57de2521"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8a63565b57de2521(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8A63565B57DE2521,
        GROUP_NAME,
        "count_rust_forst_a_z_8a63565b57de2521"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8a63565b57de2521)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8a63565b57de2521)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8a63565b57de2521)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8a63565b57de2521)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8a63565b57de2521)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8a63565b57de2521)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8a63565b57de2521)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8a63565b57de2521)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8a63565b57de2521)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8a63565b57de2521)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8a63565b57de2521)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8a63565b57de2521)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8a63565b57de2521)]
    fn reference_8a63565b57de2521(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8a63565b57de2521"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_81e40833a9d6f3ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_81E40833A9D6F3AE, GROUP_NAME, "count_rust_s_81e40833a9d6f3ae")]
    #[bench::empty(args = (0usize), setup = setup_rust_81e40833a9d6f3ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_81e40833a9d6f3ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_81e40833a9d6f3ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_81e40833a9d6f3ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_81e40833a9d6f3ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_81e40833a9d6f3ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_81e40833a9d6f3ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_81e40833a9d6f3ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_81e40833a9d6f3ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_81e40833a9d6f3ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_81e40833a9d6f3ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_81e40833a9d6f3ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_81e40833a9d6f3ae)]
    fn rust_81e40833a9d6f3ae(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_81e40833a9d6f3ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_81e40833a9d6f3ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_81E40833A9D6F3AE,
        GROUP_NAME,
        "count_rust_s_81e40833a9d6f3ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_81e40833a9d6f3ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_81e40833a9d6f3ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_81e40833a9d6f3ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_81e40833a9d6f3ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_81e40833a9d6f3ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_81e40833a9d6f3ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_81e40833a9d6f3ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_81e40833a9d6f3ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_81e40833a9d6f3ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_81e40833a9d6f3ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_81e40833a9d6f3ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_81e40833a9d6f3ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_81e40833a9d6f3ae)]
    fn reference_81e40833a9d6f3ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_81e40833a9d6f3ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0cfdbc936a81635(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E0CFDBC936A81635, GROUP_NAME, "count_rust_gs_e0cfdbc936a81635")]
    #[bench::empty(args = (0usize), setup = setup_rust_e0cfdbc936a81635)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0cfdbc936a81635)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0cfdbc936a81635)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0cfdbc936a81635)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0cfdbc936a81635)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0cfdbc936a81635)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0cfdbc936a81635)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0cfdbc936a81635)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0cfdbc936a81635)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0cfdbc936a81635)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0cfdbc936a81635)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0cfdbc936a81635)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0cfdbc936a81635)]
    fn rust_e0cfdbc936a81635(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0cfdbc936a81635"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0cfdbc936a81635(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0CFDBC936A81635,
        GROUP_NAME,
        "count_rust_gs_e0cfdbc936a81635"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0cfdbc936a81635)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0cfdbc936a81635)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0cfdbc936a81635)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0cfdbc936a81635)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0cfdbc936a81635)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0cfdbc936a81635)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0cfdbc936a81635)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0cfdbc936a81635)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0cfdbc936a81635)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0cfdbc936a81635)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0cfdbc936a81635)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0cfdbc936a81635)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0cfdbc936a81635)]
    fn reference_e0cfdbc936a81635(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0cfdbc936a81635"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4e38618e102f4e86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4E38618E102F4E86,
        GROUP_NAME,
        "count_java_2_ff_5_cc_4e38618e102f4e86"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4e38618e102f4e86)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4e38618e102f4e86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4e38618e102f4e86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4e38618e102f4e86)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4e38618e102f4e86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4e38618e102f4e86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4e38618e102f4e86)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4e38618e102f4e86)]
    #[bench::space_run(args = (8usize), setup = setup_native_4e38618e102f4e86)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4e38618e102f4e86)]
    #[bench::alternating(args = (10usize), setup = setup_native_4e38618e102f4e86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4e38618e102f4e86)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4e38618e102f4e86)]
    fn native_4e38618e102f4e86(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4e38618e102f4e86"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e38618e102f4e86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4E38618E102F4E86,
        GROUP_NAME,
        "count_rust_2_ff_5_cc_4e38618e102f4e86"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4e38618e102f4e86)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e38618e102f4e86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e38618e102f4e86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e38618e102f4e86)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e38618e102f4e86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e38618e102f4e86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e38618e102f4e86)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e38618e102f4e86)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e38618e102f4e86)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e38618e102f4e86)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e38618e102f4e86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e38618e102f4e86)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e38618e102f4e86)]
    fn rust_4e38618e102f4e86(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e38618e102f4e86"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e38618e102f4e86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E38618E102F4E86,
        GROUP_NAME,
        "count_rust_2_ff_5_cc_4e38618e102f4e86"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e38618e102f4e86)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e38618e102f4e86)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e38618e102f4e86)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e38618e102f4e86)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e38618e102f4e86)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e38618e102f4e86)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e38618e102f4e86)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e38618e102f4e86)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e38618e102f4e86)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e38618e102f4e86)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e38618e102f4e86)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e38618e102f4e86)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e38618e102f4e86)]
    fn reference_4e38618e102f4e86(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e38618e102f4e86"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d095833fbcfc5dc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D095833FBCFC5DC5,
        GROUP_NAME,
        "count_rust_a_za_z_d095833fbcfc5dc5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d095833fbcfc5dc5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d095833fbcfc5dc5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d095833fbcfc5dc5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d095833fbcfc5dc5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d095833fbcfc5dc5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d095833fbcfc5dc5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d095833fbcfc5dc5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d095833fbcfc5dc5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d095833fbcfc5dc5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d095833fbcfc5dc5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d095833fbcfc5dc5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d095833fbcfc5dc5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d095833fbcfc5dc5)]
    fn rust_d095833fbcfc5dc5(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d095833fbcfc5dc5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d095833fbcfc5dc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D095833FBCFC5DC5,
        GROUP_NAME,
        "count_rust_a_za_z_d095833fbcfc5dc5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d095833fbcfc5dc5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d095833fbcfc5dc5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d095833fbcfc5dc5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d095833fbcfc5dc5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d095833fbcfc5dc5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d095833fbcfc5dc5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d095833fbcfc5dc5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d095833fbcfc5dc5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d095833fbcfc5dc5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d095833fbcfc5dc5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d095833fbcfc5dc5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d095833fbcfc5dc5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d095833fbcfc5dc5)]
    fn reference_d095833fbcfc5dc5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d095833fbcfc5dc5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_973a7d7ca03520ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_973A7D7CA03520AC,
        GROUP_NAME,
        "count_rust_java_javax_973a7d7ca03520ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_973a7d7ca03520ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_973a7d7ca03520ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_973a7d7ca03520ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_973a7d7ca03520ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_973a7d7ca03520ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_973a7d7ca03520ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_973a7d7ca03520ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_973a7d7ca03520ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_973a7d7ca03520ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_973a7d7ca03520ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_973a7d7ca03520ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_973a7d7ca03520ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_973a7d7ca03520ac)]
    fn rust_973a7d7ca03520ac(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_973a7d7ca03520ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_973a7d7ca03520ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_973A7D7CA03520AC,
        GROUP_NAME,
        "count_rust_java_javax_973a7d7ca03520ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_973a7d7ca03520ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_973a7d7ca03520ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_973a7d7ca03520ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_973a7d7ca03520ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_973a7d7ca03520ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_973a7d7ca03520ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_973a7d7ca03520ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_973a7d7ca03520ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_973a7d7ca03520ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_973a7d7ca03520ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_973a7d7ca03520ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_973a7d7ca03520ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_973a7d7ca03520ac)]
    fn reference_973a7d7ca03520ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_973a7d7ca03520ac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2671e12ec60f7b20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2671E12EC60F7B20,
        GROUP_NAME,
        "count_java_pattern_2671e12ec60f7b20"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2671e12ec60f7b20)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2671e12ec60f7b20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2671e12ec60f7b20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2671e12ec60f7b20)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2671e12ec60f7b20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2671e12ec60f7b20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2671e12ec60f7b20)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2671e12ec60f7b20)]
    #[bench::space_run(args = (8usize), setup = setup_native_2671e12ec60f7b20)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2671e12ec60f7b20)]
    #[bench::alternating(args = (10usize), setup = setup_native_2671e12ec60f7b20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2671e12ec60f7b20)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2671e12ec60f7b20)]
    fn native_2671e12ec60f7b20(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2671e12ec60f7b20"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2671e12ec60f7b20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2671E12EC60F7B20,
        GROUP_NAME,
        "count_rust_pattern_2671e12ec60f7b20"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2671e12ec60f7b20)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2671e12ec60f7b20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2671e12ec60f7b20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2671e12ec60f7b20)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2671e12ec60f7b20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2671e12ec60f7b20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2671e12ec60f7b20)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2671e12ec60f7b20)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2671e12ec60f7b20)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2671e12ec60f7b20)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2671e12ec60f7b20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2671e12ec60f7b20)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2671e12ec60f7b20)]
    fn rust_2671e12ec60f7b20(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2671e12ec60f7b20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2671e12ec60f7b20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2671E12EC60F7B20,
        GROUP_NAME,
        "count_rust_pattern_2671e12ec60f7b20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2671e12ec60f7b20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2671e12ec60f7b20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2671e12ec60f7b20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2671e12ec60f7b20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2671e12ec60f7b20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2671e12ec60f7b20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2671e12ec60f7b20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2671e12ec60f7b20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2671e12ec60f7b20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2671e12ec60f7b20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2671e12ec60f7b20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2671e12ec60f7b20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2671e12ec60f7b20)]
    fn reference_2671e12ec60f7b20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2671e12ec60f7b20"
        );
        std::hint::black_box(result)
    }
    fn setup_native_95d2c53b6f1c916a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_95D2C53B6F1C916A,
        GROUP_NAME,
        "count_java_2_ff_5_cc_95d2c53b6f1c916a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_95d2c53b6f1c916a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_95d2c53b6f1c916a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_95d2c53b6f1c916a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_95d2c53b6f1c916a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_95d2c53b6f1c916a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_95d2c53b6f1c916a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_95d2c53b6f1c916a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_95d2c53b6f1c916a)]
    #[bench::space_run(args = (8usize), setup = setup_native_95d2c53b6f1c916a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_95d2c53b6f1c916a)]
    #[bench::alternating(args = (10usize), setup = setup_native_95d2c53b6f1c916a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_95d2c53b6f1c916a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_95d2c53b6f1c916a)]
    fn native_95d2c53b6f1c916a(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_95d2c53b6f1c916a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_95d2c53b6f1c916a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_95D2C53B6F1C916A,
        GROUP_NAME,
        "count_rust_2_ff_5_cc_95d2c53b6f1c916a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_95d2c53b6f1c916a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_95d2c53b6f1c916a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_95d2c53b6f1c916a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_95d2c53b6f1c916a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_95d2c53b6f1c916a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_95d2c53b6f1c916a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_95d2c53b6f1c916a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_95d2c53b6f1c916a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_95d2c53b6f1c916a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_95d2c53b6f1c916a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_95d2c53b6f1c916a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_95d2c53b6f1c916a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_95d2c53b6f1c916a)]
    fn rust_95d2c53b6f1c916a(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_95d2c53b6f1c916a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95d2c53b6f1c916a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95D2C53B6F1C916A,
        GROUP_NAME,
        "count_rust_2_ff_5_cc_95d2c53b6f1c916a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95d2c53b6f1c916a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95d2c53b6f1c916a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95d2c53b6f1c916a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95d2c53b6f1c916a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95d2c53b6f1c916a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95d2c53b6f1c916a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95d2c53b6f1c916a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95d2c53b6f1c916a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95d2c53b6f1c916a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95d2c53b6f1c916a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95d2c53b6f1c916a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95d2c53b6f1c916a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95d2c53b6f1c916a)]
    fn reference_95d2c53b6f1c916a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95d2c53b6f1c916a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6db0ab7ae7e3b4ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6DB0AB7AE7E3B4ED,
        GROUP_NAME,
        "count_java_xml_xml_vm_xml_6db0ab7ae7e3b4ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6db0ab7ae7e3b4ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6db0ab7ae7e3b4ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6db0ab7ae7e3b4ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6db0ab7ae7e3b4ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6db0ab7ae7e3b4ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6db0ab7ae7e3b4ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6db0ab7ae7e3b4ed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6db0ab7ae7e3b4ed)]
    #[bench::space_run(args = (8usize), setup = setup_native_6db0ab7ae7e3b4ed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6db0ab7ae7e3b4ed)]
    #[bench::alternating(args = (10usize), setup = setup_native_6db0ab7ae7e3b4ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6db0ab7ae7e3b4ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6db0ab7ae7e3b4ed)]
    fn native_6db0ab7ae7e3b4ed(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6db0ab7ae7e3b4ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6db0ab7ae7e3b4ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6DB0AB7AE7E3B4ED,
        GROUP_NAME,
        "count_rust_xml_xml_vm_xml_6db0ab7ae7e3b4ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6db0ab7ae7e3b4ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6db0ab7ae7e3b4ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6db0ab7ae7e3b4ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6db0ab7ae7e3b4ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6db0ab7ae7e3b4ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6db0ab7ae7e3b4ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6db0ab7ae7e3b4ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6db0ab7ae7e3b4ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6db0ab7ae7e3b4ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6db0ab7ae7e3b4ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6db0ab7ae7e3b4ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6db0ab7ae7e3b4ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6db0ab7ae7e3b4ed)]
    fn rust_6db0ab7ae7e3b4ed(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6db0ab7ae7e3b4ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6db0ab7ae7e3b4ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6DB0AB7AE7E3B4ED,
        GROUP_NAME,
        "count_rust_xml_xml_vm_xml_6db0ab7ae7e3b4ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6db0ab7ae7e3b4ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6db0ab7ae7e3b4ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6db0ab7ae7e3b4ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6db0ab7ae7e3b4ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6db0ab7ae7e3b4ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6db0ab7ae7e3b4ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6db0ab7ae7e3b4ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6db0ab7ae7e3b4ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6db0ab7ae7e3b4ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6db0ab7ae7e3b4ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6db0ab7ae7e3b4ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6db0ab7ae7e3b4ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6db0ab7ae7e3b4ed)]
    fn reference_6db0ab7ae7e3b4ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6db0ab7ae7e3b4ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_930a8cbfb9e9fec7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_930A8CBFB9E9FEC7, GROUP_NAME, "count_rust_t_t_930a8cbfb9e9fec7")]
    #[bench::empty(args = (0usize), setup = setup_rust_930a8cbfb9e9fec7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_930a8cbfb9e9fec7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_930a8cbfb9e9fec7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_930a8cbfb9e9fec7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_930a8cbfb9e9fec7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_930a8cbfb9e9fec7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_930a8cbfb9e9fec7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_930a8cbfb9e9fec7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_930a8cbfb9e9fec7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_930a8cbfb9e9fec7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_930a8cbfb9e9fec7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_930a8cbfb9e9fec7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_930a8cbfb9e9fec7)]
    fn rust_930a8cbfb9e9fec7(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_930a8cbfb9e9fec7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_930a8cbfb9e9fec7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_930A8CBFB9E9FEC7,
        GROUP_NAME,
        "count_rust_t_t_930a8cbfb9e9fec7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_930a8cbfb9e9fec7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_930a8cbfb9e9fec7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_930a8cbfb9e9fec7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_930a8cbfb9e9fec7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_930a8cbfb9e9fec7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_930a8cbfb9e9fec7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_930a8cbfb9e9fec7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_930a8cbfb9e9fec7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_930a8cbfb9e9fec7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_930a8cbfb9e9fec7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_930a8cbfb9e9fec7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_930a8cbfb9e9fec7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_930a8cbfb9e9fec7)]
    fn reference_930a8cbfb9e9fec7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_930a8cbfb9e9fec7"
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
                criterion::BenchmarkId::new(NATIVE_8A63565B57DE2521.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8a63565b57de2521(regime);
                    bencher.iter(|| native_8a63565b57de2521(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8A63565B57DE2521.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8a63565b57de2521(regime);
                    bencher.iter(|| rust_8a63565b57de2521(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8A63565B57DE2521.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8a63565b57de2521(regime);
                    bencher.iter(|| reference_8a63565b57de2521(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_81E40833A9D6F3AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_81e40833a9d6f3ae(regime);
                    bencher.iter(|| rust_81e40833a9d6f3ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_81E40833A9D6F3AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_81e40833a9d6f3ae(regime);
                    bencher.iter(|| reference_81e40833a9d6f3ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0CFDBC936A81635.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0cfdbc936a81635(regime);
                    bencher.iter(|| rust_e0cfdbc936a81635(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0CFDBC936A81635.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0cfdbc936a81635(regime);
                    bencher.iter(|| reference_e0cfdbc936a81635(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4E38618E102F4E86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4e38618e102f4e86(regime);
                    bencher.iter(|| native_4e38618e102f4e86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E38618E102F4E86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e38618e102f4e86(regime);
                    bencher.iter(|| rust_4e38618e102f4e86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E38618E102F4E86.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e38618e102f4e86(regime);
                    bencher.iter(|| reference_4e38618e102f4e86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D095833FBCFC5DC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d095833fbcfc5dc5(regime);
                    bencher.iter(|| rust_d095833fbcfc5dc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D095833FBCFC5DC5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d095833fbcfc5dc5(regime);
                    bencher.iter(|| reference_d095833fbcfc5dc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_973A7D7CA03520AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_973a7d7ca03520ac(regime);
                    bencher.iter(|| rust_973a7d7ca03520ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_973A7D7CA03520AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_973a7d7ca03520ac(regime);
                    bencher.iter(|| reference_973a7d7ca03520ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2671E12EC60F7B20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2671e12ec60f7b20(regime);
                    bencher.iter(|| native_2671e12ec60f7b20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2671E12EC60F7B20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2671e12ec60f7b20(regime);
                    bencher.iter(|| rust_2671e12ec60f7b20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2671E12EC60F7B20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2671e12ec60f7b20(regime);
                    bencher.iter(|| reference_2671e12ec60f7b20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_95D2C53B6F1C916A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_95d2c53b6f1c916a(regime);
                    bencher.iter(|| native_95d2c53b6f1c916a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_95D2C53B6F1C916A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_95d2c53b6f1c916a(regime);
                    bencher.iter(|| rust_95d2c53b6f1c916a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95D2C53B6F1C916A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95d2c53b6f1c916a(regime);
                    bencher.iter(|| reference_95d2c53b6f1c916a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6DB0AB7AE7E3B4ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6db0ab7ae7e3b4ed(regime);
                    bencher.iter(|| native_6db0ab7ae7e3b4ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6DB0AB7AE7E3B4ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6db0ab7ae7e3b4ed(regime);
                    bencher.iter(|| rust_6db0ab7ae7e3b4ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6DB0AB7AE7E3B4ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6db0ab7ae7e3b4ed(regime);
                    bencher.iter(|| reference_6db0ab7ae7e3b4ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_930A8CBFB9E9FEC7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_930a8cbfb9e9fec7(regime);
                    bencher.iter(|| rust_930a8cbfb9e9fec7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_930A8CBFB9E9FEC7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_930a8cbfb9e9fec7(regime);
                    bencher.iter(|| reference_930a8cbfb9e9fec7(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_8A63565B57DE2521 , RUST_8A63565B57DE2521 , REFERENCE_8A63565B57DE2521 , RUST_81E40833A9D6F3AE , REFERENCE_81E40833A9D6F3AE , RUST_E0CFDBC936A81635 , REFERENCE_E0CFDBC936A81635 , NATIVE_4E38618E102F4E86 , RUST_4E38618E102F4E86 , REFERENCE_4E38618E102F4E86 , RUST_D095833FBCFC5DC5 , REFERENCE_D095833FBCFC5DC5 , RUST_973A7D7CA03520AC , REFERENCE_973A7D7CA03520AC , NATIVE_2671E12EC60F7B20 , RUST_2671E12EC60F7B20 , REFERENCE_2671E12EC60F7B20 , NATIVE_95D2C53B6F1C916A , RUST_95D2C53B6F1C916A , REFERENCE_95D2C53B6F1C916A , NATIVE_6DB0AB7AE7E3B4ED , RUST_6DB0AB7AE7E3B4ED , REFERENCE_6DB0AB7AE7E3B4ED , RUST_930A8CBFB9E9FEC7 , REFERENCE_930A8CBFB9E9FEC7] , } , } ,);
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
