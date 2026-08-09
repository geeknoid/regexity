//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_lookbehind_000";
regexity::regex!(
    Native0,
    "(?<!(^|[A-Z_]))(?=[A-Z])|(?<!^)(?=[A-Z][a-z])",
    dialect = Java
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "(?<!\\$)\\$(?!\\$)", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "(?<!^)(\\\\|/){2,}", dialect = Java);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "(?<=]])(?=>)", dialect = Java);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "(?i)(?<=tried to access class )([a-z_$][a-z\\d_$]*\\.)*[a-z_$][a-z\\d_$]*",
    dialect = Java
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "\\b(?:mailto:|(?:news|(?:ht|f)tps?)://|(?<![\\p{L}0-9_.])www\\.)[-A-Za-z0-9+$&@#/%?=~_|!:,.;()]*[-A-Za-z0-9+$&@#/%=~_|()]",
    dialect = Java
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "\\b(?:mailto:|(?:news|(?:ht|f)tps?)://|(?<![\\p{L}0-9_.])www\\.)[-A-Za-z0-9+$&@#/%?=~_|!:,.;]*[-A-Za-z0-9+$&@#/%=~_|]",
    dialect = Java
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "\\b(mailto:|(news|(ht|f)tp(s?))://|((?<![\\p{L}0-9_.])(www\\.)))[-A-Za-z0-9+$&@#/%?=~_|!:,.;()]*[-A-Za-z0-9+$&@#/%=~_|()]",
    dialect = Java
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "\\b(mailto:|(news|(ht|f)tp(s?))://|((?<![\\p{L}0-9_.])(www\\.)))[-A-Za-z0-9+$&@#/%?=~_|!:,.;]*[-A-Za-z0-9+$&@#/%=~_|]",
    dialect = Java
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "with|and|(?<!padd)in", dialect = Java);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
static ENTRIES: [support::Entry; 10usize] = [
    support::Entry {
        local: 0usize,
        index: 1130usize,
        id: "0e1d4a3ccfcc8981",
        pattern: "(?<!(^|[A-Z_]))(?=[A-Z])|(?<!^)(?=[A-Z][a-z])",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/metrics2/sink/PrometheusMetricsSink.java",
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
            "regex parse error:\n    (?<!(^|[A-Z_]))(?=[A-Z])|(?<!^)(?=[A-Z][a-z])\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 1161usize,
        id: "4c60abe98da0980d",
        pattern: "(?<!\\$)\\$(?!\\$)",
        engine: "Java Pattern",
        url: "https://github.com/spring-projects/spring-framework/blob/b28569119fe7193adb4035d156b00b701c810a89/spring-core/src/main/java/org/springframework/aot/hint/SimpleTypeReference.java",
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
            "regex parse error:\n    (?<!\\$)\\$(?!\\$)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 1214usize,
        id: "0318db71f1ed0d20",
        pattern: "(?<!^)(\\\\|/){2,}",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-hdfs-project/hadoop-hdfs/src/main/java/org/apache/hadoop/hdfs/server/datanode/fsdataset/FsVolumeSpi.java",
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
            "regex parse error:\n    (?<!^)(\\\\|/){2,}\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 1275usize,
        id: "5ed1d925fa2c7c95",
        pattern: "(?<=]])(?=>)",
        engine: "Java Pattern",
        url: "https://github.com/junit-team/junit5/blob/9cd9a3cfb6cd98aec355bd49fc8d801058762441/junit-platform-reporting/src/main/java/org/junit/platform/reporting/legacy/xml/XmlReportWriter.java",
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
            "regex parse error:\n    (?<=]])(?=>)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 1452usize,
        id: "e989ce338dd38c89",
        pattern: "(?i)(?<=tried to access class )([a-z_$][a-z\\d_$]*\\.)*[a-z_$][a-z\\d_$]*",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.compiler/share/classes/com/sun/tools/javac/main/Main.java",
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
            "regex parse error:\n    (?i)(?<=tried to access class )([a-z_$][a-z\\d_$]*\\.)*[a-z_$][a-z\\d_$]*\n        ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 7609usize,
        id: "2c45517110341e68",
        pattern: "\\b(?:mailto:|(?:news|(?:ht|f)tps?)://|(?<![\\p{L}0-9_.])www\\.)[-A-Za-z0-9+$&@#/%?=~_|!:,.;()]*[-A-Za-z0-9+$&@#/%=~_|()]",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/util/src/com/intellij/util/io/URLUtil.java",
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
            "regex parse error:\n    \\b(?:mailto:|(?:news|(?:ht|f)tps?)://|(?<![\\p{L}0-9_.])www\\.)[-A-Za-z0-9+$&@#/%?=~_|!:,.;()]*[-A-Za-z0-9+$&@#/%=~_|()]\n                                          ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 7610usize,
        id: "561b0a422b2ac7e0",
        pattern: "\\b(?:mailto:|(?:news|(?:ht|f)tps?)://|(?<![\\p{L}0-9_.])www\\.)[-A-Za-z0-9+$&@#/%?=~_|!:,.;]*[-A-Za-z0-9+$&@#/%=~_|]",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/util/src/com/intellij/util/io/URLUtil.java",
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
            "regex parse error:\n    \\b(?:mailto:|(?:news|(?:ht|f)tps?)://|(?<![\\p{L}0-9_.])www\\.)[-A-Za-z0-9+$&@#/%?=~_|!:,.;]*[-A-Za-z0-9+$&@#/%=~_|]\n                                          ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 7714usize,
        id: "c205efbd5c199008",
        pattern: "\\b(mailto:|(news|(ht|f)tp(s?))://|((?<![\\p{L}0-9_.])(www\\.)))[-A-Za-z0-9+$&@#/%?=~_|!:,.;()]*[-A-Za-z0-9+$&@#/%=~_|()]",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/util/src/com/intellij/util/io/URLUtil.java",
        dialect: "java",
        native: Some(native_count_7),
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
            "regex parse error:\n    \\b(mailto:|(news|(ht|f)tp(s?))://|((?<![\\p{L}0-9_.])(www\\.)))[-A-Za-z0-9+$&@#/%?=~_|!:,.;()]*[-A-Za-z0-9+$&@#/%=~_|()]\n                                       ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 7715usize,
        id: "4bb744aad7890200",
        pattern: "\\b(mailto:|(news|(ht|f)tp(s?))://|((?<![\\p{L}0-9_.])(www\\.)))[-A-Za-z0-9+$&@#/%?=~_|!:,.;]*[-A-Za-z0-9+$&@#/%=~_|]",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/util/src/com/intellij/util/io/URLUtil.java",
        dialect: "java",
        native: Some(native_count_8),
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
            "regex parse error:\n    \\b(mailto:|(news|(ht|f)tp(s?))://|((?<![\\p{L}0-9_.])(www\\.)))[-A-Za-z0-9+$&@#/%?=~_|!:,.;]*[-A-Za-z0-9+$&@#/%=~_|]\n                                       ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 13915usize,
        id: "96382e73e37b6b63",
        pattern: "with|and|(?<!padd)in",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.base/share/classes/sun/security/util/AlgorithmDecomposer.java",
        dialect: "java",
        native: Some(native_count_9),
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
            "regex parse error:\n    with|and|(?<!padd)in\n             ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_0e1d4a3ccfcc8981(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0E1D4A3CCFCC8981,
        GROUP_NAME,
        "count_java_a_z_a_z_0e1d4a3ccfcc8981"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0e1d4a3ccfcc8981)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0e1d4a3ccfcc8981)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0e1d4a3ccfcc8981)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0e1d4a3ccfcc8981)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0e1d4a3ccfcc8981)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0e1d4a3ccfcc8981)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0e1d4a3ccfcc8981)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0e1d4a3ccfcc8981)]
    #[bench::space_run(args = (8usize), setup = setup_native_0e1d4a3ccfcc8981)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0e1d4a3ccfcc8981)]
    #[bench::alternating(args = (10usize), setup = setup_native_0e1d4a3ccfcc8981)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0e1d4a3ccfcc8981)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0e1d4a3ccfcc8981)]
    fn native_0e1d4a3ccfcc8981(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0e1d4a3ccfcc8981"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4c60abe98da0980d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4C60ABE98DA0980D,
        GROUP_NAME,
        "count_java_pattern_4c60abe98da0980d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4c60abe98da0980d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4c60abe98da0980d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4c60abe98da0980d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4c60abe98da0980d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4c60abe98da0980d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4c60abe98da0980d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4c60abe98da0980d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4c60abe98da0980d)]
    #[bench::space_run(args = (8usize), setup = setup_native_4c60abe98da0980d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4c60abe98da0980d)]
    #[bench::alternating(args = (10usize), setup = setup_native_4c60abe98da0980d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4c60abe98da0980d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4c60abe98da0980d)]
    fn native_4c60abe98da0980d(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4c60abe98da0980d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0318db71f1ed0d20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_0318DB71F1ED0D20, GROUP_NAME, "count_java_2_0318db71f1ed0d20")]
    #[bench::empty(args = (0usize), setup = setup_native_0318db71f1ed0d20)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0318db71f1ed0d20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0318db71f1ed0d20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0318db71f1ed0d20)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0318db71f1ed0d20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0318db71f1ed0d20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0318db71f1ed0d20)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0318db71f1ed0d20)]
    #[bench::space_run(args = (8usize), setup = setup_native_0318db71f1ed0d20)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0318db71f1ed0d20)]
    #[bench::alternating(args = (10usize), setup = setup_native_0318db71f1ed0d20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0318db71f1ed0d20)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0318db71f1ed0d20)]
    fn native_0318db71f1ed0d20(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0318db71f1ed0d20"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5ed1d925fa2c7c95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5ED1D925FA2C7C95,
        GROUP_NAME,
        "count_java_pattern_5ed1d925fa2c7c95"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ed1d925fa2c7c95)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ed1d925fa2c7c95)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ed1d925fa2c7c95)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ed1d925fa2c7c95)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ed1d925fa2c7c95)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ed1d925fa2c7c95)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ed1d925fa2c7c95)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ed1d925fa2c7c95)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ed1d925fa2c7c95)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ed1d925fa2c7c95)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ed1d925fa2c7c95)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ed1d925fa2c7c95)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ed1d925fa2c7c95)]
    fn native_5ed1d925fa2c7c95(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ed1d925fa2c7c95"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e989ce338dd38c89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E989CE338DD38C89,
        GROUP_NAME,
        "count_java_i_tried_to_access_e989ce338dd38c89"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e989ce338dd38c89)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e989ce338dd38c89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e989ce338dd38c89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e989ce338dd38c89)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e989ce338dd38c89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e989ce338dd38c89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e989ce338dd38c89)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e989ce338dd38c89)]
    #[bench::space_run(args = (8usize), setup = setup_native_e989ce338dd38c89)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e989ce338dd38c89)]
    #[bench::alternating(args = (10usize), setup = setup_native_e989ce338dd38c89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e989ce338dd38c89)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e989ce338dd38c89)]
    fn native_e989ce338dd38c89(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e989ce338dd38c89"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2c45517110341e68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2C45517110341E68,
        GROUP_NAME,
        "count_java_b_mailto_news_ht_2c45517110341e68"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2c45517110341e68)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2c45517110341e68)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2c45517110341e68)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2c45517110341e68)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2c45517110341e68)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2c45517110341e68)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2c45517110341e68)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2c45517110341e68)]
    #[bench::space_run(args = (8usize), setup = setup_native_2c45517110341e68)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2c45517110341e68)]
    #[bench::alternating(args = (10usize), setup = setup_native_2c45517110341e68)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2c45517110341e68)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2c45517110341e68)]
    fn native_2c45517110341e68(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2c45517110341e68"
        );
        std::hint::black_box(result)
    }
    fn setup_native_561b0a422b2ac7e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_561B0A422B2AC7E0,
        GROUP_NAME,
        "count_java_b_mailto_news_ht_561b0a422b2ac7e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_561b0a422b2ac7e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_561b0a422b2ac7e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_561b0a422b2ac7e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_561b0a422b2ac7e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_561b0a422b2ac7e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_561b0a422b2ac7e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_561b0a422b2ac7e0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_561b0a422b2ac7e0)]
    #[bench::space_run(args = (8usize), setup = setup_native_561b0a422b2ac7e0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_561b0a422b2ac7e0)]
    #[bench::alternating(args = (10usize), setup = setup_native_561b0a422b2ac7e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_561b0a422b2ac7e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_561b0a422b2ac7e0)]
    fn native_561b0a422b2ac7e0(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_561b0a422b2ac7e0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c205efbd5c199008(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C205EFBD5C199008,
        GROUP_NAME,
        "count_java_b_mailto_news_ht_c205efbd5c199008"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c205efbd5c199008)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c205efbd5c199008)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c205efbd5c199008)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c205efbd5c199008)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c205efbd5c199008)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c205efbd5c199008)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c205efbd5c199008)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c205efbd5c199008)]
    #[bench::space_run(args = (8usize), setup = setup_native_c205efbd5c199008)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c205efbd5c199008)]
    #[bench::alternating(args = (10usize), setup = setup_native_c205efbd5c199008)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c205efbd5c199008)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c205efbd5c199008)]
    fn native_c205efbd5c199008(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c205efbd5c199008"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4bb744aad7890200(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4BB744AAD7890200,
        GROUP_NAME,
        "count_java_b_mailto_news_ht_4bb744aad7890200"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4bb744aad7890200)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4bb744aad7890200)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4bb744aad7890200)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4bb744aad7890200)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4bb744aad7890200)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4bb744aad7890200)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4bb744aad7890200)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4bb744aad7890200)]
    #[bench::space_run(args = (8usize), setup = setup_native_4bb744aad7890200)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4bb744aad7890200)]
    #[bench::alternating(args = (10usize), setup = setup_native_4bb744aad7890200)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4bb744aad7890200)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4bb744aad7890200)]
    fn native_4bb744aad7890200(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4bb744aad7890200"
        );
        std::hint::black_box(result)
    }
    fn setup_native_96382e73e37b6b63(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_96382E73E37B6B63,
        GROUP_NAME,
        "count_java_with_and_padd_in_96382e73e37b6b63"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_96382e73e37b6b63)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_96382e73e37b6b63)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_96382e73e37b6b63)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_96382e73e37b6b63)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_96382e73e37b6b63)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_96382e73e37b6b63)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_96382e73e37b6b63)]
    #[bench::zero_run(args = (7usize), setup = setup_native_96382e73e37b6b63)]
    #[bench::space_run(args = (8usize), setup = setup_native_96382e73e37b6b63)]
    #[bench::newline_run(args = (9usize), setup = setup_native_96382e73e37b6b63)]
    #[bench::alternating(args = (10usize), setup = setup_native_96382e73e37b6b63)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_96382e73e37b6b63)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_96382e73e37b6b63)]
    fn native_96382e73e37b6b63(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_96382e73e37b6b63"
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
                criterion::BenchmarkId::new(NATIVE_0E1D4A3CCFCC8981.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0e1d4a3ccfcc8981(regime);
                    bencher.iter(|| native_0e1d4a3ccfcc8981(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4C60ABE98DA0980D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4c60abe98da0980d(regime);
                    bencher.iter(|| native_4c60abe98da0980d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0318DB71F1ED0D20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0318db71f1ed0d20(regime);
                    bencher.iter(|| native_0318db71f1ed0d20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5ED1D925FA2C7C95.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ed1d925fa2c7c95(regime);
                    bencher.iter(|| native_5ed1d925fa2c7c95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E989CE338DD38C89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e989ce338dd38c89(regime);
                    bencher.iter(|| native_e989ce338dd38c89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2C45517110341E68.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2c45517110341e68(regime);
                    bencher.iter(|| native_2c45517110341e68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_561B0A422B2AC7E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_561b0a422b2ac7e0(regime);
                    bencher.iter(|| native_561b0a422b2ac7e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C205EFBD5C199008.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c205efbd5c199008(regime);
                    bencher.iter(|| native_c205efbd5c199008(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4BB744AAD7890200.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4bb744aad7890200(regime);
                    bencher.iter(|| native_4bb744aad7890200(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_96382E73E37B6B63.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_96382e73e37b6b63(regime);
                    bencher.iter(|| native_96382e73e37b6b63(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_0E1D4A3CCFCC8981 , NATIVE_4C60ABE98DA0980D , NATIVE_0318DB71F1ED0D20 , NATIVE_5ED1D925FA2C7C95 , NATIVE_E989CE338DD38C89 , NATIVE_2C45517110341E68 , NATIVE_561B0A422B2AC7E0 , NATIVE_C205EFBD5C199008 , NATIVE_4BB744AAD7890200 , NATIVE_96382E73E37B6B63] , } , } ,);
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
