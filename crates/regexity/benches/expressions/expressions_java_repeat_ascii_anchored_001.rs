//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_repeat_ascii_anchored_001";
regexity::regex!(Native0, "^\\p{ASCII}*$", dialect = Java);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^\\p{ASCII}*$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^[a-zA-Z0-9-]*\\.?[a-zA-Z0-9-]*$", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^[a-zA-Z0-9-]*\\.?[a-zA-Z0-9-]*$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^(!)?~", dialect = Java);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^(!)?~", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^/?[a-zA-Z]:", dialect = Java);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^/?[a-zA-Z]:", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^/?[a-zA-Z]:\\\\", dialect = Java);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^/?[a-zA-Z]:\\\\", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^/?[a-zA-Z]:/", dialect = Java);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^/?[a-zA-Z]:/", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^#([A-Fa-f0-9]{8})$", dialect = Java);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^#([A-Fa-f0-9]{8})$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^#([A-Fa-f0-9]{6})$", dialect = Java);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^#([A-Fa-f0-9]{6})$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^processor[ \t]:[ \t]*([0-9]*)", dialect = Java);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^processor[ \t]:[ \t]*([0-9]*)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^cpu MHz[ \t]*:[ \t]*([0-9.]*)", dialect = Java);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^cpu MHz[ \t]*:[ \t]*([0-9.]*)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^core id[ \t]*:[ \t]*([0-9]*)", dialect = Java);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^core id[ \t]*:[ \t]*([0-9]*)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^physical id[ \t]*:[ \t]*([0-9]*)",
    dialect = Java
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^physical id[ \t]*:[ \t]*([0-9]*)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "\\b(file:///)[-A-Za-z0-9+$&@#/%?=~_|!:,.;]*[-A-Za-z0-9+$&@#/%=~_|]",
    dialect = Java
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "\\b(file:///)[-A-Za-z0-9+$&@#/%?=~_|!:,.;]*[-A-Za-z0-9+$&@#/%=~_|]",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\b[A-Za-z_][A-Za-z0-9_.]*\\b", dialect = Java);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\b[A-Za-z_][A-Za-z0-9_.]*\\b", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "[\"']+$", dialect = Java);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "[\"']+$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
static ENTRIES: [support::Entry; 15usize] = [
    support::Entry {
        local: 0usize,
        index: 12010usize,
        id: "4d3a7a57dec05a6a",
        pattern: "^\\p{ASCII}*$",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/cql3/functions/types/TypeCodec.java",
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
        index: 11490usize,
        id: "39e4cd697b7c4bd6",
        pattern: "^[a-zA-Z0-9-]*\\.?[a-zA-Z0-9-]*$",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/service/AsyncProfilerService.java",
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
        index: 8732usize,
        id: "fce3daa5d1369fa0",
        pattern: "^(!)?~",
        engine: "Kotlin Regex (Java Pattern)",
        url: "https://github.com/pinterest/ktlint/blob/c0e93fbf5a677bd563098de21f8d2f2228e86050/ktlint-cli/src/main/kotlin/io/github/ktlint/core/cli/internal/FileUtils.kt",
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
        index: 10447usize,
        id: "ae0f5c25ab39e62b",
        pattern: "^/?[a-zA-Z]:",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/fs/Path.java",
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
        index: 10450usize,
        id: "fcaf1d50908fc66b",
        pattern: "^/?[a-zA-Z]:\\\\",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/fs/shell/PathData.java",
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
        index: 10448usize,
        id: "fdff9801f361d8cc",
        pattern: "^/?[a-zA-Z]:/",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/fs/shell/PathData.java",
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
        index: 8680usize,
        id: "5408a3bd48b9c9e1",
        pattern: "^#([A-Fa-f0-9]{8})$",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/devkit/intellij.devkit.themes/src/ThemeColorAnnotator.java",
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
        index: 8678usize,
        id: "d9f8b410cecbe723",
        pattern: "^#([A-Fa-f0-9]{6})$",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/devkit/intellij.devkit.themes/src/ThemeColorAnnotator.java",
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
        index: 12800usize,
        id: "ca1a63d2b80deea4",
        pattern: "^processor[ \t]:[ \t]*([0-9]*)",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/util/SysInfoLinux.java",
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
        index: 12427usize,
        id: "12fb3c980bf78faf",
        pattern: "^cpu MHz[ \t]*:[ \t]*([0-9.]*)",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/util/SysInfoLinux.java",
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
    support::Entry {
        local: 10usize,
        index: 12426usize,
        id: "c4adc42b4790d896",
        pattern: "^core id[ \t]*:[ \t]*([0-9]*)",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/util/SysInfoLinux.java",
        dialect: "java",
        native: Some(native_count_10),
        rust: Some(rust_count_10),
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
        local: 11usize,
        index: 12784usize,
        id: "c60d2f3fbb4034fc",
        pattern: "^physical id[ \t]*:[ \t]*([0-9]*)",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/util/SysInfoLinux.java",
        dialect: "java",
        native: Some(native_count_11),
        rust: Some(rust_count_11),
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
        local: 12usize,
        index: 7698usize,
        id: "b490b247312e8c1a",
        pattern: "\\b(file:///)[-A-Za-z0-9+$&@#/%?=~_|!:,.;]*[-A-Za-z0-9+$&@#/%=~_|]",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/util/src/com/intellij/util/io/URLUtil.java",
        dialect: "java",
        native: Some(native_count_12),
        rust: Some(rust_count_12),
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
        local: 13usize,
        index: 7827usize,
        id: "6a446f0f456e2511",
        pattern: "\\b[A-Za-z_][A-Za-z0-9_.]*\\b",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/esql/src/internalClusterTest/java/org/elasticsearch/xpack/esql/EsqlQueryDatasetResolver.java",
        dialect: "java",
        native: Some(native_count_13),
        rust: Some(rust_count_13),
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
        local: 14usize,
        index: 5330usize,
        id: "3f587bd75e36126f",
        pattern: "[\"']+$",
        engine: "Java Pattern",
        url: "https://github.com/apache/kafka/blob/74e37d733b9515823c5100ce30ad1211f25a6b3f/tools/src/main/java/org/apache/kafka/tools/filter/TopicFilter.java",
        dialect: "java",
        native: Some(native_count_14),
        rust: Some(rust_count_14),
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
    fn setup_native_4d3a7a57dec05a6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4D3A7A57DEC05A6A,
        GROUP_NAME,
        "count_java_p_ascii_4d3a7a57dec05a6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4d3a7a57dec05a6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4d3a7a57dec05a6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4d3a7a57dec05a6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4d3a7a57dec05a6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4d3a7a57dec05a6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4d3a7a57dec05a6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4d3a7a57dec05a6a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4d3a7a57dec05a6a)]
    #[bench::space_run(args = (8usize), setup = setup_native_4d3a7a57dec05a6a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4d3a7a57dec05a6a)]
    #[bench::alternating(args = (10usize), setup = setup_native_4d3a7a57dec05a6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4d3a7a57dec05a6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4d3a7a57dec05a6a)]
    fn native_4d3a7a57dec05a6a(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4d3a7a57dec05a6a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4d3a7a57dec05a6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4D3A7A57DEC05A6A,
        GROUP_NAME,
        "count_rust_p_ascii_4d3a7a57dec05a6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4d3a7a57dec05a6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4d3a7a57dec05a6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4d3a7a57dec05a6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4d3a7a57dec05a6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4d3a7a57dec05a6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4d3a7a57dec05a6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4d3a7a57dec05a6a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4d3a7a57dec05a6a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4d3a7a57dec05a6a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4d3a7a57dec05a6a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4d3a7a57dec05a6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4d3a7a57dec05a6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4d3a7a57dec05a6a)]
    fn rust_4d3a7a57dec05a6a(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4d3a7a57dec05a6a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4d3a7a57dec05a6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4D3A7A57DEC05A6A,
        GROUP_NAME,
        "count_rust_p_ascii_4d3a7a57dec05a6a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4d3a7a57dec05a6a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4d3a7a57dec05a6a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4d3a7a57dec05a6a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4d3a7a57dec05a6a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4d3a7a57dec05a6a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4d3a7a57dec05a6a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4d3a7a57dec05a6a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4d3a7a57dec05a6a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4d3a7a57dec05a6a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4d3a7a57dec05a6a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4d3a7a57dec05a6a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4d3a7a57dec05a6a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4d3a7a57dec05a6a)]
    fn reference_4d3a7a57dec05a6a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4d3a7a57dec05a6a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_39e4cd697b7c4bd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_39E4CD697B7C4BD6,
        GROUP_NAME,
        "count_java_a_za_z0_9_39e4cd697b7c4bd6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_39e4cd697b7c4bd6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_39e4cd697b7c4bd6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_39e4cd697b7c4bd6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_39e4cd697b7c4bd6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_39e4cd697b7c4bd6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_39e4cd697b7c4bd6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_39e4cd697b7c4bd6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_39e4cd697b7c4bd6)]
    #[bench::space_run(args = (8usize), setup = setup_native_39e4cd697b7c4bd6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_39e4cd697b7c4bd6)]
    #[bench::alternating(args = (10usize), setup = setup_native_39e4cd697b7c4bd6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_39e4cd697b7c4bd6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_39e4cd697b7c4bd6)]
    fn native_39e4cd697b7c4bd6(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_39e4cd697b7c4bd6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_39e4cd697b7c4bd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_39E4CD697B7C4BD6,
        GROUP_NAME,
        "count_rust_a_za_z0_9_39e4cd697b7c4bd6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_39e4cd697b7c4bd6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_39e4cd697b7c4bd6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_39e4cd697b7c4bd6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_39e4cd697b7c4bd6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_39e4cd697b7c4bd6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_39e4cd697b7c4bd6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_39e4cd697b7c4bd6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_39e4cd697b7c4bd6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_39e4cd697b7c4bd6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_39e4cd697b7c4bd6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_39e4cd697b7c4bd6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_39e4cd697b7c4bd6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_39e4cd697b7c4bd6)]
    fn rust_39e4cd697b7c4bd6(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_39e4cd697b7c4bd6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_39e4cd697b7c4bd6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_39E4CD697B7C4BD6,
        GROUP_NAME,
        "count_rust_a_za_z0_9_39e4cd697b7c4bd6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_39e4cd697b7c4bd6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_39e4cd697b7c4bd6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_39e4cd697b7c4bd6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_39e4cd697b7c4bd6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_39e4cd697b7c4bd6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_39e4cd697b7c4bd6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_39e4cd697b7c4bd6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_39e4cd697b7c4bd6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_39e4cd697b7c4bd6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_39e4cd697b7c4bd6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_39e4cd697b7c4bd6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_39e4cd697b7c4bd6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_39e4cd697b7c4bd6)]
    fn reference_39e4cd697b7c4bd6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_39e4cd697b7c4bd6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fce3daa5d1369fa0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FCE3DAA5D1369FA0,
        GROUP_NAME,
        "count_rust_pattern_fce3daa5d1369fa0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fce3daa5d1369fa0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fce3daa5d1369fa0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fce3daa5d1369fa0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fce3daa5d1369fa0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fce3daa5d1369fa0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fce3daa5d1369fa0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fce3daa5d1369fa0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fce3daa5d1369fa0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fce3daa5d1369fa0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fce3daa5d1369fa0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fce3daa5d1369fa0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fce3daa5d1369fa0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fce3daa5d1369fa0)]
    fn rust_fce3daa5d1369fa0(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fce3daa5d1369fa0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fce3daa5d1369fa0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FCE3DAA5D1369FA0,
        GROUP_NAME,
        "count_rust_pattern_fce3daa5d1369fa0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fce3daa5d1369fa0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fce3daa5d1369fa0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fce3daa5d1369fa0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fce3daa5d1369fa0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fce3daa5d1369fa0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fce3daa5d1369fa0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fce3daa5d1369fa0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fce3daa5d1369fa0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fce3daa5d1369fa0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fce3daa5d1369fa0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fce3daa5d1369fa0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fce3daa5d1369fa0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fce3daa5d1369fa0)]
    fn reference_fce3daa5d1369fa0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fce3daa5d1369fa0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae0f5c25ab39e62b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE0F5C25AB39E62B,
        GROUP_NAME,
        "count_rust_a_za_z_ae0f5c25ab39e62b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae0f5c25ab39e62b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae0f5c25ab39e62b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae0f5c25ab39e62b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae0f5c25ab39e62b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae0f5c25ab39e62b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae0f5c25ab39e62b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae0f5c25ab39e62b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae0f5c25ab39e62b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae0f5c25ab39e62b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae0f5c25ab39e62b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae0f5c25ab39e62b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae0f5c25ab39e62b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae0f5c25ab39e62b)]
    fn rust_ae0f5c25ab39e62b(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae0f5c25ab39e62b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae0f5c25ab39e62b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE0F5C25AB39E62B,
        GROUP_NAME,
        "count_rust_a_za_z_ae0f5c25ab39e62b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae0f5c25ab39e62b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae0f5c25ab39e62b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae0f5c25ab39e62b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae0f5c25ab39e62b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae0f5c25ab39e62b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae0f5c25ab39e62b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae0f5c25ab39e62b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae0f5c25ab39e62b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae0f5c25ab39e62b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae0f5c25ab39e62b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae0f5c25ab39e62b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae0f5c25ab39e62b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae0f5c25ab39e62b)]
    fn reference_ae0f5c25ab39e62b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae0f5c25ab39e62b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fcaf1d50908fc66b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FCAF1D50908FC66B,
        GROUP_NAME,
        "count_rust_a_za_z_fcaf1d50908fc66b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fcaf1d50908fc66b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fcaf1d50908fc66b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fcaf1d50908fc66b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fcaf1d50908fc66b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fcaf1d50908fc66b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fcaf1d50908fc66b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fcaf1d50908fc66b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fcaf1d50908fc66b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fcaf1d50908fc66b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fcaf1d50908fc66b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fcaf1d50908fc66b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fcaf1d50908fc66b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fcaf1d50908fc66b)]
    fn rust_fcaf1d50908fc66b(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fcaf1d50908fc66b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fcaf1d50908fc66b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FCAF1D50908FC66B,
        GROUP_NAME,
        "count_rust_a_za_z_fcaf1d50908fc66b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fcaf1d50908fc66b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fcaf1d50908fc66b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fcaf1d50908fc66b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fcaf1d50908fc66b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fcaf1d50908fc66b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fcaf1d50908fc66b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fcaf1d50908fc66b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fcaf1d50908fc66b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fcaf1d50908fc66b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fcaf1d50908fc66b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fcaf1d50908fc66b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fcaf1d50908fc66b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fcaf1d50908fc66b)]
    fn reference_fcaf1d50908fc66b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fcaf1d50908fc66b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fdff9801f361d8cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FDFF9801F361D8CC,
        GROUP_NAME,
        "count_rust_a_za_z_fdff9801f361d8cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fdff9801f361d8cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fdff9801f361d8cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fdff9801f361d8cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fdff9801f361d8cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fdff9801f361d8cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fdff9801f361d8cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fdff9801f361d8cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fdff9801f361d8cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fdff9801f361d8cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fdff9801f361d8cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fdff9801f361d8cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fdff9801f361d8cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fdff9801f361d8cc)]
    fn rust_fdff9801f361d8cc(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fdff9801f361d8cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fdff9801f361d8cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FDFF9801F361D8CC,
        GROUP_NAME,
        "count_rust_a_za_z_fdff9801f361d8cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fdff9801f361d8cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fdff9801f361d8cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fdff9801f361d8cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fdff9801f361d8cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fdff9801f361d8cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fdff9801f361d8cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fdff9801f361d8cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fdff9801f361d8cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fdff9801f361d8cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fdff9801f361d8cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fdff9801f361d8cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fdff9801f361d8cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fdff9801f361d8cc)]
    fn reference_fdff9801f361d8cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fdff9801f361d8cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5408a3bd48b9c9e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5408A3BD48B9C9E1,
        GROUP_NAME,
        "count_java_a_fa_f0_9_5408a3bd48b9c9e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5408a3bd48b9c9e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5408a3bd48b9c9e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5408a3bd48b9c9e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5408a3bd48b9c9e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5408a3bd48b9c9e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5408a3bd48b9c9e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5408a3bd48b9c9e1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5408a3bd48b9c9e1)]
    #[bench::space_run(args = (8usize), setup = setup_native_5408a3bd48b9c9e1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5408a3bd48b9c9e1)]
    #[bench::alternating(args = (10usize), setup = setup_native_5408a3bd48b9c9e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5408a3bd48b9c9e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5408a3bd48b9c9e1)]
    fn native_5408a3bd48b9c9e1(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5408a3bd48b9c9e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5408a3bd48b9c9e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5408A3BD48B9C9E1,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_5408a3bd48b9c9e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5408a3bd48b9c9e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5408a3bd48b9c9e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5408a3bd48b9c9e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5408a3bd48b9c9e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5408a3bd48b9c9e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5408a3bd48b9c9e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5408a3bd48b9c9e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5408a3bd48b9c9e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5408a3bd48b9c9e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5408a3bd48b9c9e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5408a3bd48b9c9e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5408a3bd48b9c9e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5408a3bd48b9c9e1)]
    fn rust_5408a3bd48b9c9e1(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5408a3bd48b9c9e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5408a3bd48b9c9e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5408A3BD48B9C9E1,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_5408a3bd48b9c9e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5408a3bd48b9c9e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5408a3bd48b9c9e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5408a3bd48b9c9e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5408a3bd48b9c9e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5408a3bd48b9c9e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5408a3bd48b9c9e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5408a3bd48b9c9e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5408a3bd48b9c9e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5408a3bd48b9c9e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5408a3bd48b9c9e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5408a3bd48b9c9e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5408a3bd48b9c9e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5408a3bd48b9c9e1)]
    fn reference_5408a3bd48b9c9e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5408a3bd48b9c9e1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d9f8b410cecbe723(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D9F8B410CECBE723,
        GROUP_NAME,
        "count_java_a_fa_f0_9_d9f8b410cecbe723"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d9f8b410cecbe723)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d9f8b410cecbe723)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d9f8b410cecbe723)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d9f8b410cecbe723)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d9f8b410cecbe723)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d9f8b410cecbe723)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d9f8b410cecbe723)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d9f8b410cecbe723)]
    #[bench::space_run(args = (8usize), setup = setup_native_d9f8b410cecbe723)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d9f8b410cecbe723)]
    #[bench::alternating(args = (10usize), setup = setup_native_d9f8b410cecbe723)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d9f8b410cecbe723)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d9f8b410cecbe723)]
    fn native_d9f8b410cecbe723(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d9f8b410cecbe723"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d9f8b410cecbe723(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D9F8B410CECBE723,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_d9f8b410cecbe723"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d9f8b410cecbe723)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d9f8b410cecbe723)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d9f8b410cecbe723)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d9f8b410cecbe723)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d9f8b410cecbe723)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d9f8b410cecbe723)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d9f8b410cecbe723)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d9f8b410cecbe723)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d9f8b410cecbe723)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d9f8b410cecbe723)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d9f8b410cecbe723)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d9f8b410cecbe723)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d9f8b410cecbe723)]
    fn rust_d9f8b410cecbe723(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d9f8b410cecbe723"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d9f8b410cecbe723(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D9F8B410CECBE723,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_d9f8b410cecbe723"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d9f8b410cecbe723)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d9f8b410cecbe723)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d9f8b410cecbe723)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d9f8b410cecbe723)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d9f8b410cecbe723)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d9f8b410cecbe723)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d9f8b410cecbe723)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d9f8b410cecbe723)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d9f8b410cecbe723)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d9f8b410cecbe723)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d9f8b410cecbe723)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d9f8b410cecbe723)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d9f8b410cecbe723)]
    fn reference_d9f8b410cecbe723(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d9f8b410cecbe723"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca1a63d2b80deea4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA1A63D2B80DEEA4,
        GROUP_NAME,
        "count_rust_processor_0_9_ca1a63d2b80deea4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca1a63d2b80deea4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca1a63d2b80deea4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca1a63d2b80deea4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca1a63d2b80deea4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca1a63d2b80deea4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca1a63d2b80deea4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca1a63d2b80deea4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca1a63d2b80deea4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca1a63d2b80deea4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca1a63d2b80deea4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca1a63d2b80deea4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca1a63d2b80deea4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca1a63d2b80deea4)]
    fn rust_ca1a63d2b80deea4(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca1a63d2b80deea4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca1a63d2b80deea4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA1A63D2B80DEEA4,
        GROUP_NAME,
        "count_rust_processor_0_9_ca1a63d2b80deea4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca1a63d2b80deea4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca1a63d2b80deea4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca1a63d2b80deea4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca1a63d2b80deea4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca1a63d2b80deea4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca1a63d2b80deea4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca1a63d2b80deea4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca1a63d2b80deea4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca1a63d2b80deea4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca1a63d2b80deea4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca1a63d2b80deea4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca1a63d2b80deea4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca1a63d2b80deea4)]
    fn reference_ca1a63d2b80deea4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca1a63d2b80deea4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_12fb3c980bf78faf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_12FB3C980BF78FAF,
        GROUP_NAME,
        "count_rust_cpu_mhz_0_9_12fb3c980bf78faf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_12fb3c980bf78faf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_12fb3c980bf78faf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_12fb3c980bf78faf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_12fb3c980bf78faf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_12fb3c980bf78faf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_12fb3c980bf78faf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_12fb3c980bf78faf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_12fb3c980bf78faf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_12fb3c980bf78faf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_12fb3c980bf78faf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_12fb3c980bf78faf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_12fb3c980bf78faf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_12fb3c980bf78faf)]
    fn rust_12fb3c980bf78faf(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_12fb3c980bf78faf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_12fb3c980bf78faf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_12FB3C980BF78FAF,
        GROUP_NAME,
        "count_rust_cpu_mhz_0_9_12fb3c980bf78faf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_12fb3c980bf78faf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_12fb3c980bf78faf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_12fb3c980bf78faf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_12fb3c980bf78faf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_12fb3c980bf78faf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_12fb3c980bf78faf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_12fb3c980bf78faf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_12fb3c980bf78faf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_12fb3c980bf78faf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_12fb3c980bf78faf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_12fb3c980bf78faf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_12fb3c980bf78faf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_12fb3c980bf78faf)]
    fn reference_12fb3c980bf78faf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_12fb3c980bf78faf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c4adc42b4790d896(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C4ADC42B4790D896,
        GROUP_NAME,
        "count_rust_core_id_0_9_c4adc42b4790d896"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c4adc42b4790d896)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c4adc42b4790d896)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c4adc42b4790d896)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c4adc42b4790d896)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c4adc42b4790d896)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c4adc42b4790d896)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c4adc42b4790d896)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c4adc42b4790d896)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c4adc42b4790d896)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c4adc42b4790d896)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c4adc42b4790d896)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c4adc42b4790d896)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c4adc42b4790d896)]
    fn rust_c4adc42b4790d896(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c4adc42b4790d896"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c4adc42b4790d896(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C4ADC42B4790D896,
        GROUP_NAME,
        "count_rust_core_id_0_9_c4adc42b4790d896"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c4adc42b4790d896)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c4adc42b4790d896)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c4adc42b4790d896)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c4adc42b4790d896)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c4adc42b4790d896)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c4adc42b4790d896)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c4adc42b4790d896)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c4adc42b4790d896)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c4adc42b4790d896)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c4adc42b4790d896)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c4adc42b4790d896)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c4adc42b4790d896)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c4adc42b4790d896)]
    fn reference_c4adc42b4790d896(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c4adc42b4790d896"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c60d2f3fbb4034fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C60D2F3FBB4034FC,
        GROUP_NAME,
        "count_rust_physical_id_0_9_c60d2f3fbb4034fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c60d2f3fbb4034fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c60d2f3fbb4034fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c60d2f3fbb4034fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c60d2f3fbb4034fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c60d2f3fbb4034fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c60d2f3fbb4034fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c60d2f3fbb4034fc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c60d2f3fbb4034fc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c60d2f3fbb4034fc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c60d2f3fbb4034fc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c60d2f3fbb4034fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c60d2f3fbb4034fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c60d2f3fbb4034fc)]
    fn rust_c60d2f3fbb4034fc(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c60d2f3fbb4034fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c60d2f3fbb4034fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C60D2F3FBB4034FC,
        GROUP_NAME,
        "count_rust_physical_id_0_9_c60d2f3fbb4034fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c60d2f3fbb4034fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c60d2f3fbb4034fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c60d2f3fbb4034fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c60d2f3fbb4034fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c60d2f3fbb4034fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c60d2f3fbb4034fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c60d2f3fbb4034fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c60d2f3fbb4034fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c60d2f3fbb4034fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c60d2f3fbb4034fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c60d2f3fbb4034fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c60d2f3fbb4034fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c60d2f3fbb4034fc)]
    fn reference_c60d2f3fbb4034fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c60d2f3fbb4034fc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b490b247312e8c1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B490B247312E8C1A,
        GROUP_NAME,
        "count_java_b_file_a_za_b490b247312e8c1a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b490b247312e8c1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b490b247312e8c1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b490b247312e8c1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b490b247312e8c1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b490b247312e8c1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b490b247312e8c1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b490b247312e8c1a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b490b247312e8c1a)]
    #[bench::space_run(args = (8usize), setup = setup_native_b490b247312e8c1a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b490b247312e8c1a)]
    #[bench::alternating(args = (10usize), setup = setup_native_b490b247312e8c1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b490b247312e8c1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b490b247312e8c1a)]
    fn native_b490b247312e8c1a(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b490b247312e8c1a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b490b247312e8c1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B490B247312E8C1A,
        GROUP_NAME,
        "count_rust_b_file_a_za_b490b247312e8c1a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b490b247312e8c1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b490b247312e8c1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b490b247312e8c1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b490b247312e8c1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b490b247312e8c1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b490b247312e8c1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b490b247312e8c1a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b490b247312e8c1a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b490b247312e8c1a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b490b247312e8c1a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b490b247312e8c1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b490b247312e8c1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b490b247312e8c1a)]
    fn rust_b490b247312e8c1a(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b490b247312e8c1a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b490b247312e8c1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B490B247312E8C1A,
        GROUP_NAME,
        "count_rust_b_file_a_za_b490b247312e8c1a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b490b247312e8c1a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b490b247312e8c1a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b490b247312e8c1a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b490b247312e8c1a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b490b247312e8c1a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b490b247312e8c1a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b490b247312e8c1a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b490b247312e8c1a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b490b247312e8c1a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b490b247312e8c1a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b490b247312e8c1a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b490b247312e8c1a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b490b247312e8c1a)]
    fn reference_b490b247312e8c1a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b490b247312e8c1a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6a446f0f456e2511(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6A446F0F456E2511,
        GROUP_NAME,
        "count_java_b_a_za_z_6a446f0f456e2511"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6a446f0f456e2511)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a446f0f456e2511)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a446f0f456e2511)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a446f0f456e2511)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a446f0f456e2511)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a446f0f456e2511)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a446f0f456e2511)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a446f0f456e2511)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a446f0f456e2511)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a446f0f456e2511)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a446f0f456e2511)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a446f0f456e2511)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a446f0f456e2511)]
    fn native_6a446f0f456e2511(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a446f0f456e2511"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a446f0f456e2511(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A446F0F456E2511,
        GROUP_NAME,
        "count_rust_b_a_za_z_6a446f0f456e2511"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a446f0f456e2511)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a446f0f456e2511)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a446f0f456e2511)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a446f0f456e2511)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a446f0f456e2511)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a446f0f456e2511)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a446f0f456e2511)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a446f0f456e2511)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a446f0f456e2511)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a446f0f456e2511)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a446f0f456e2511)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a446f0f456e2511)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a446f0f456e2511)]
    fn rust_6a446f0f456e2511(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a446f0f456e2511"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a446f0f456e2511(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A446F0F456E2511,
        GROUP_NAME,
        "count_rust_b_a_za_z_6a446f0f456e2511"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a446f0f456e2511)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a446f0f456e2511)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a446f0f456e2511)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a446f0f456e2511)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a446f0f456e2511)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a446f0f456e2511)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a446f0f456e2511)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a446f0f456e2511)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a446f0f456e2511)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a446f0f456e2511)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a446f0f456e2511)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a446f0f456e2511)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a446f0f456e2511)]
    fn reference_6a446f0f456e2511(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a446f0f456e2511"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3f587bd75e36126f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3F587BD75E36126F,
        GROUP_NAME,
        "count_java_pattern_3f587bd75e36126f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3f587bd75e36126f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3f587bd75e36126f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3f587bd75e36126f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3f587bd75e36126f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3f587bd75e36126f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3f587bd75e36126f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3f587bd75e36126f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3f587bd75e36126f)]
    #[bench::space_run(args = (8usize), setup = setup_native_3f587bd75e36126f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3f587bd75e36126f)]
    #[bench::alternating(args = (10usize), setup = setup_native_3f587bd75e36126f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3f587bd75e36126f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3f587bd75e36126f)]
    fn native_3f587bd75e36126f(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3f587bd75e36126f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f587bd75e36126f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F587BD75E36126F,
        GROUP_NAME,
        "count_rust_pattern_3f587bd75e36126f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f587bd75e36126f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f587bd75e36126f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f587bd75e36126f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f587bd75e36126f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f587bd75e36126f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f587bd75e36126f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f587bd75e36126f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f587bd75e36126f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f587bd75e36126f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f587bd75e36126f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f587bd75e36126f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f587bd75e36126f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f587bd75e36126f)]
    fn rust_3f587bd75e36126f(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f587bd75e36126f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f587bd75e36126f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F587BD75E36126F,
        GROUP_NAME,
        "count_rust_pattern_3f587bd75e36126f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f587bd75e36126f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f587bd75e36126f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f587bd75e36126f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f587bd75e36126f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f587bd75e36126f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f587bd75e36126f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f587bd75e36126f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f587bd75e36126f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f587bd75e36126f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f587bd75e36126f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f587bd75e36126f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f587bd75e36126f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f587bd75e36126f)]
    fn reference_3f587bd75e36126f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f587bd75e36126f"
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
                criterion::BenchmarkId::new(NATIVE_4D3A7A57DEC05A6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4d3a7a57dec05a6a(regime);
                    bencher.iter(|| native_4d3a7a57dec05a6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4D3A7A57DEC05A6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4d3a7a57dec05a6a(regime);
                    bencher.iter(|| rust_4d3a7a57dec05a6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4D3A7A57DEC05A6A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4d3a7a57dec05a6a(regime);
                    bencher.iter(|| reference_4d3a7a57dec05a6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_39E4CD697B7C4BD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_39e4cd697b7c4bd6(regime);
                    bencher.iter(|| native_39e4cd697b7c4bd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_39E4CD697B7C4BD6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_39e4cd697b7c4bd6(regime);
                    bencher.iter(|| rust_39e4cd697b7c4bd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_39E4CD697B7C4BD6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_39e4cd697b7c4bd6(regime);
                    bencher.iter(|| reference_39e4cd697b7c4bd6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FCE3DAA5D1369FA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fce3daa5d1369fa0(regime);
                    bencher.iter(|| rust_fce3daa5d1369fa0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FCE3DAA5D1369FA0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fce3daa5d1369fa0(regime);
                    bencher.iter(|| reference_fce3daa5d1369fa0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE0F5C25AB39E62B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae0f5c25ab39e62b(regime);
                    bencher.iter(|| rust_ae0f5c25ab39e62b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE0F5C25AB39E62B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae0f5c25ab39e62b(regime);
                    bencher.iter(|| reference_ae0f5c25ab39e62b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FCAF1D50908FC66B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fcaf1d50908fc66b(regime);
                    bencher.iter(|| rust_fcaf1d50908fc66b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FCAF1D50908FC66B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fcaf1d50908fc66b(regime);
                    bencher.iter(|| reference_fcaf1d50908fc66b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FDFF9801F361D8CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fdff9801f361d8cc(regime);
                    bencher.iter(|| rust_fdff9801f361d8cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FDFF9801F361D8CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fdff9801f361d8cc(regime);
                    bencher.iter(|| reference_fdff9801f361d8cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5408A3BD48B9C9E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5408a3bd48b9c9e1(regime);
                    bencher.iter(|| native_5408a3bd48b9c9e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5408A3BD48B9C9E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5408a3bd48b9c9e1(regime);
                    bencher.iter(|| rust_5408a3bd48b9c9e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5408A3BD48B9C9E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5408a3bd48b9c9e1(regime);
                    bencher.iter(|| reference_5408a3bd48b9c9e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D9F8B410CECBE723.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d9f8b410cecbe723(regime);
                    bencher.iter(|| native_d9f8b410cecbe723(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D9F8B410CECBE723.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d9f8b410cecbe723(regime);
                    bencher.iter(|| rust_d9f8b410cecbe723(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D9F8B410CECBE723.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d9f8b410cecbe723(regime);
                    bencher.iter(|| reference_d9f8b410cecbe723(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA1A63D2B80DEEA4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca1a63d2b80deea4(regime);
                    bencher.iter(|| rust_ca1a63d2b80deea4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA1A63D2B80DEEA4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca1a63d2b80deea4(regime);
                    bencher.iter(|| reference_ca1a63d2b80deea4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_12FB3C980BF78FAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_12fb3c980bf78faf(regime);
                    bencher.iter(|| rust_12fb3c980bf78faf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_12FB3C980BF78FAF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_12fb3c980bf78faf(regime);
                    bencher.iter(|| reference_12fb3c980bf78faf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C4ADC42B4790D896.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c4adc42b4790d896(regime);
                    bencher.iter(|| rust_c4adc42b4790d896(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C4ADC42B4790D896.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c4adc42b4790d896(regime);
                    bencher.iter(|| reference_c4adc42b4790d896(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C60D2F3FBB4034FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c60d2f3fbb4034fc(regime);
                    bencher.iter(|| rust_c60d2f3fbb4034fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C60D2F3FBB4034FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c60d2f3fbb4034fc(regime);
                    bencher.iter(|| reference_c60d2f3fbb4034fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B490B247312E8C1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b490b247312e8c1a(regime);
                    bencher.iter(|| native_b490b247312e8c1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B490B247312E8C1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b490b247312e8c1a(regime);
                    bencher.iter(|| rust_b490b247312e8c1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B490B247312E8C1A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b490b247312e8c1a(regime);
                    bencher.iter(|| reference_b490b247312e8c1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6A446F0F456E2511.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a446f0f456e2511(regime);
                    bencher.iter(|| native_6a446f0f456e2511(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A446F0F456E2511.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a446f0f456e2511(regime);
                    bencher.iter(|| rust_6a446f0f456e2511(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A446F0F456E2511.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a446f0f456e2511(regime);
                    bencher.iter(|| reference_6a446f0f456e2511(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3F587BD75E36126F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3f587bd75e36126f(regime);
                    bencher.iter(|| native_3f587bd75e36126f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F587BD75E36126F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f587bd75e36126f(regime);
                    bencher.iter(|| rust_3f587bd75e36126f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F587BD75E36126F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f587bd75e36126f(regime);
                    bencher.iter(|| reference_3f587bd75e36126f(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_4D3A7A57DEC05A6A , RUST_4D3A7A57DEC05A6A , REFERENCE_4D3A7A57DEC05A6A , NATIVE_39E4CD697B7C4BD6 , RUST_39E4CD697B7C4BD6 , REFERENCE_39E4CD697B7C4BD6 , RUST_FCE3DAA5D1369FA0 , REFERENCE_FCE3DAA5D1369FA0 , RUST_AE0F5C25AB39E62B , REFERENCE_AE0F5C25AB39E62B , RUST_FCAF1D50908FC66B , REFERENCE_FCAF1D50908FC66B , RUST_FDFF9801F361D8CC , REFERENCE_FDFF9801F361D8CC , NATIVE_5408A3BD48B9C9E1 , RUST_5408A3BD48B9C9E1 , REFERENCE_5408A3BD48B9C9E1 , NATIVE_D9F8B410CECBE723 , RUST_D9F8B410CECBE723 , REFERENCE_D9F8B410CECBE723 , RUST_CA1A63D2B80DEEA4 , REFERENCE_CA1A63D2B80DEEA4 , RUST_12FB3C980BF78FAF , REFERENCE_12FB3C980BF78FAF , RUST_C4ADC42B4790D896 , REFERENCE_C4ADC42B4790D896 , RUST_C60D2F3FBB4034FC , REFERENCE_C60D2F3FBB4034FC , NATIVE_B490B247312E8C1A , RUST_B490B247312E8C1A , REFERENCE_B490B247312E8C1A , NATIVE_6A446F0F456E2511 , RUST_6A446F0F456E2511 , REFERENCE_6A446F0F456E2511 , NATIVE_3F587BD75E36126F , RUST_3F587BD75E36126F , REFERENCE_3F587BD75E36126F] , } , } ,);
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
