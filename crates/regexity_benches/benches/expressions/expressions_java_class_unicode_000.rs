//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_class_unicode_000";
regexity::regex!(Native0, "(\\.Group[\\d+])", dialect = Java);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(\\.Group[\\d+])", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "(\\.Fraction[\\d+])", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(\\.Fraction[\\d+])", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "(\\.Color[\\d+])", dialect = Java);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "(\\.Color[\\d+])", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(.)([A-Z][a-z])", dialect = Java);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(.)([A-Z][a-z])", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(?i)noresize", dialect = Java);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(?i)noresize", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "[^{]\\{[0-9]", dialect = Java);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "[^{]\\{[0-9]", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "[^']'[^']", dialect = Java);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "[^']'[^']", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\\\(\\d)", dialect = Java);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\\\(\\d)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "_2.1[0-9]", dialect = Java);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "_2.1[0-9]", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "RTSP/\\d\\.\\d", dialect = Java);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "RTSP/\\d\\.\\d", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "ICU License - ICU 1.8.1 and later",
    dialect = Java
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "ICU License - ICU 1.8.1 and later", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[^a-z0-9.,_\\-() ]", dialect = Java);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[^a-z0-9.,_\\-() ]", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "[^a-zA-Z0-9:_]", dialect = Java);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "[^a-zA-Z0-9:_]", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\p{Cntrl}", dialect = Java);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\p{Cntrl}", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "[^A-Z_]", dialect = Java);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "[^A-Z_]", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\p{Cc}", dialect = Java);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\p{Cc}", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "[^a-zA-Z1-9]", dialect = Java);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "[^a-zA-Z1-9]", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "[\\t\\n\\r\\s]", dialect = Java);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "[\\t\\n\\r\\s]", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "[._-]|\\s|\\d", dialect = Java);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "[._-]|\\s|\\d", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "[^\\d._-]", dialect = Java);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "[^\\d._-]", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
static ENTRIES: [support::Entry; 20usize] = [
    support::Entry {
        local: 0usize,
        index: 2619usize,
        id: "2e2c1fa786fb3b44",
        pattern: "(\\.Group[\\d+])",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/devkit/intellij.devkit.themes/src/ThemeJsonUtil.java",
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
        index: 2618usize,
        id: "9c9123acfa1b9387",
        pattern: "(\\.Fraction[\\d+])",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/devkit/intellij.devkit.themes/src/ThemeJsonUtil.java",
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
        index: 2617usize,
        id: "c449404a339e7748",
        pattern: "(\\.Color[\\d+])",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/devkit/intellij.devkit.themes/src/ThemeJsonUtil.java",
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
        index: 628usize,
        id: "25ce554e87e5b659",
        pattern: "(.)([A-Z][a-z])",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-docs/src/main/java/org/apache/flink/docs/configuration/ConfigOptionsDocGenerator.java",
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
        index: 1595usize,
        id: "1bc0737fd8182e29",
        pattern: "(?i)noresize",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/theme/KeycloakSanitizerPolicy.java",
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
        index: 6120usize,
        id: "c0cba680e726cd47",
        pattern: "[^{]\\{[0-9]",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/misc/theme-verifier/src/main/java/org/keycloak/themeverifier/VerifyMessageProperties.java",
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
        index: 5861usize,
        id: "b955bc9892773320",
        pattern: "[^']'[^']",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/misc/theme-verifier/src/main/java/org/keycloak/themeverifier/VerifyMessageProperties.java",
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
        index: 7496usize,
        id: "2900f336afa4e9b2",
        pattern: "\\\\(\\d)",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-table/flink-table-planner/src/main/java/org/apache/calcite/runtime/SqlFunctions.java",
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
        index: 12987usize,
        id: "25127991937baaaf",
        pattern: "_2.1[0-9]",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/tools/ci/flink-ci-tools/src/main/java/org/apache/flink/tools/ci/suffixcheck/ScalaSuffixChecker.java",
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
        index: 5111usize,
        id: "89494038fcad2b57",
        pattern: "RTSP/\\d\\.\\d",
        engine: "Java Pattern",
        url: "https://github.com/netty/netty/blob/b75f5fd44a6f5877dfcf5b74e74dfead995851ad/codec-http/src/main/java/io/netty/handler/codec/rtsp/RtspDecoder.java",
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
        index: 4896usize,
        id: "cd15faf69e13e4b0",
        pattern: "ICU License - ICU 1.8.1 and later",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/build-tools-internal/src/main/java/org/elasticsearch/gradle/internal/precommit/LicenseAnalyzer.java",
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
        index: 6055usize,
        id: "0051ffb650daadf2",
        pattern: "[^a-z0-9.,_\\-() ]",
        engine: "Java Pattern",
        url: "https://github.com/junit-team/junit5/blob/9cd9a3cfb6cd98aec355bd49fc8d801058762441/junit-platform-launcher/src/main/java/org/junit/platform/launcher/core/HierarchicalOutputDirectoryCreator.java",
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
        index: 6090usize,
        id: "3424f4c9423e5e64",
        pattern: "[^a-zA-Z0-9:_]",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-metrics/flink-metrics-influxdb/src/main/java/org/apache/flink/metrics/influxdb/MeasurementInfoProvider.java",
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
        index: 8110usize,
        id: "4092e076c5acefca",
        pattern: "\\p{Cntrl}",
        engine: "Java Pattern",
        url: "https://github.com/junit-team/junit5/blob/9cd9a3cfb6cd98aec355bd49fc8d801058762441/junit-platform-commons/src/main/java/org/junit/platform/commons/util/StringUtils.java",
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
        index: 5931usize,
        id: "61fd0772afc7ccac",
        pattern: "[^A-Z_]",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/model/jpa/src/main/java/org/keycloak/connections/jpa/util/JpaUtils.java",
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
    support::Entry {
        local: 15usize,
        index: 8109usize,
        id: "9d359db1044787a3",
        pattern: "\\p{Cc}",
        engine: "Java Pattern",
        url: "https://github.com/spring-projects/spring-framework/blob/b28569119fe7193adb4035d156b00b701c810a89/spring-core/src/main/java/org/springframework/core/log/LogFormatUtils.java",
        dialect: "java",
        native: Some(native_count_15),
        rust: Some(rust_count_15),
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
        local: 16usize,
        index: 6103usize,
        id: "a2824a8db5e03c88",
        pattern: "[^a-zA-Z1-9]",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/db/virtual/CollectionVirtualTableAdapter.java",
        dialect: "java",
        native: Some(native_count_16),
        rust: Some(rust_count_16),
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
        local: 17usize,
        index: 5759usize,
        id: "b925020c61ebab4e",
        pattern: "[\\t\\n\\r\\s]",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-table/flink-table-planner/src/main/java/org/apache/calcite/runtime/SqlFunctions.java",
        dialect: "java",
        native: Some(native_count_17),
        rust: Some(rust_count_17),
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
        local: 18usize,
        index: 5462usize,
        id: "d7ae2e9c745d3174",
        pattern: "[._-]|\\s|\\d",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/spellchecker/src/com/intellij/spellchecker/dictionary/DictionaryChecker.java",
        dialect: "java",
        native: Some(native_count_18),
        rust: Some(rust_count_18),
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
        local: 19usize,
        index: 5981usize,
        id: "fcd9afeaef6efcfd",
        pattern: "[^\\d._-]",
        engine: "Java Pattern",
        url: "https://github.com/apache/maven/blob/fc2cca364d269d77df24aea14ffcd92eba1105ad/compat/maven-model-builder/src/main/java/org/apache/maven/model/profile/activation/JdkVersionProfileActivator.java",
        dialect: "java",
        native: Some(native_count_19),
        rust: Some(rust_count_19),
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
    fn setup_native_2e2c1fa786fb3b44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2E2C1FA786FB3B44,
        GROUP_NAME,
        "count_java_group_d_2e2c1fa786fb3b44"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2e2c1fa786fb3b44)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2e2c1fa786fb3b44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2e2c1fa786fb3b44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2e2c1fa786fb3b44)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2e2c1fa786fb3b44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2e2c1fa786fb3b44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2e2c1fa786fb3b44)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2e2c1fa786fb3b44)]
    #[bench::space_run(args = (8usize), setup = setup_native_2e2c1fa786fb3b44)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2e2c1fa786fb3b44)]
    #[bench::alternating(args = (10usize), setup = setup_native_2e2c1fa786fb3b44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2e2c1fa786fb3b44)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2e2c1fa786fb3b44)]
    fn native_2e2c1fa786fb3b44(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2e2c1fa786fb3b44"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e2c1fa786fb3b44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2E2C1FA786FB3B44,
        GROUP_NAME,
        "count_rust_group_d_2e2c1fa786fb3b44"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2e2c1fa786fb3b44)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e2c1fa786fb3b44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e2c1fa786fb3b44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e2c1fa786fb3b44)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e2c1fa786fb3b44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e2c1fa786fb3b44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e2c1fa786fb3b44)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e2c1fa786fb3b44)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e2c1fa786fb3b44)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e2c1fa786fb3b44)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e2c1fa786fb3b44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e2c1fa786fb3b44)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e2c1fa786fb3b44)]
    fn rust_2e2c1fa786fb3b44(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e2c1fa786fb3b44"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e2c1fa786fb3b44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E2C1FA786FB3B44,
        GROUP_NAME,
        "count_rust_group_d_2e2c1fa786fb3b44"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e2c1fa786fb3b44)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e2c1fa786fb3b44)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e2c1fa786fb3b44)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e2c1fa786fb3b44)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e2c1fa786fb3b44)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e2c1fa786fb3b44)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e2c1fa786fb3b44)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e2c1fa786fb3b44)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e2c1fa786fb3b44)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e2c1fa786fb3b44)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e2c1fa786fb3b44)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e2c1fa786fb3b44)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e2c1fa786fb3b44)]
    fn reference_2e2c1fa786fb3b44(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e2c1fa786fb3b44"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9c9123acfa1b9387(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9C9123ACFA1B9387,
        GROUP_NAME,
        "count_java_fraction_d_9c9123acfa1b9387"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9c9123acfa1b9387)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9c9123acfa1b9387)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9c9123acfa1b9387)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9c9123acfa1b9387)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9c9123acfa1b9387)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9c9123acfa1b9387)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9c9123acfa1b9387)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9c9123acfa1b9387)]
    #[bench::space_run(args = (8usize), setup = setup_native_9c9123acfa1b9387)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9c9123acfa1b9387)]
    #[bench::alternating(args = (10usize), setup = setup_native_9c9123acfa1b9387)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9c9123acfa1b9387)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9c9123acfa1b9387)]
    fn native_9c9123acfa1b9387(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9c9123acfa1b9387"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9c9123acfa1b9387(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9C9123ACFA1B9387,
        GROUP_NAME,
        "count_rust_fraction_d_9c9123acfa1b9387"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9c9123acfa1b9387)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9c9123acfa1b9387)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9c9123acfa1b9387)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9c9123acfa1b9387)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9c9123acfa1b9387)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9c9123acfa1b9387)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9c9123acfa1b9387)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9c9123acfa1b9387)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9c9123acfa1b9387)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9c9123acfa1b9387)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9c9123acfa1b9387)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9c9123acfa1b9387)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9c9123acfa1b9387)]
    fn rust_9c9123acfa1b9387(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9c9123acfa1b9387"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9c9123acfa1b9387(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9C9123ACFA1B9387,
        GROUP_NAME,
        "count_rust_fraction_d_9c9123acfa1b9387"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9c9123acfa1b9387)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9c9123acfa1b9387)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9c9123acfa1b9387)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9c9123acfa1b9387)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9c9123acfa1b9387)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9c9123acfa1b9387)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9c9123acfa1b9387)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9c9123acfa1b9387)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9c9123acfa1b9387)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9c9123acfa1b9387)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9c9123acfa1b9387)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9c9123acfa1b9387)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9c9123acfa1b9387)]
    fn reference_9c9123acfa1b9387(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9c9123acfa1b9387"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c449404a339e7748(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C449404A339E7748,
        GROUP_NAME,
        "count_java_color_d_c449404a339e7748"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c449404a339e7748)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c449404a339e7748)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c449404a339e7748)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c449404a339e7748)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c449404a339e7748)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c449404a339e7748)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c449404a339e7748)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c449404a339e7748)]
    #[bench::space_run(args = (8usize), setup = setup_native_c449404a339e7748)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c449404a339e7748)]
    #[bench::alternating(args = (10usize), setup = setup_native_c449404a339e7748)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c449404a339e7748)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c449404a339e7748)]
    fn native_c449404a339e7748(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c449404a339e7748"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c449404a339e7748(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C449404A339E7748,
        GROUP_NAME,
        "count_rust_color_d_c449404a339e7748"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c449404a339e7748)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c449404a339e7748)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c449404a339e7748)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c449404a339e7748)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c449404a339e7748)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c449404a339e7748)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c449404a339e7748)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c449404a339e7748)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c449404a339e7748)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c449404a339e7748)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c449404a339e7748)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c449404a339e7748)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c449404a339e7748)]
    fn rust_c449404a339e7748(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c449404a339e7748"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c449404a339e7748(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C449404A339E7748,
        GROUP_NAME,
        "count_rust_color_d_c449404a339e7748"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c449404a339e7748)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c449404a339e7748)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c449404a339e7748)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c449404a339e7748)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c449404a339e7748)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c449404a339e7748)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c449404a339e7748)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c449404a339e7748)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c449404a339e7748)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c449404a339e7748)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c449404a339e7748)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c449404a339e7748)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c449404a339e7748)]
    fn reference_c449404a339e7748(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c449404a339e7748"
        );
        std::hint::black_box(result)
    }
    fn setup_native_25ce554e87e5b659(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_25CE554E87E5B659,
        GROUP_NAME,
        "count_java_a_z_a_z_25ce554e87e5b659"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_25ce554e87e5b659)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_25ce554e87e5b659)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_25ce554e87e5b659)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_25ce554e87e5b659)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_25ce554e87e5b659)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_25ce554e87e5b659)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_25ce554e87e5b659)]
    #[bench::zero_run(args = (7usize), setup = setup_native_25ce554e87e5b659)]
    #[bench::space_run(args = (8usize), setup = setup_native_25ce554e87e5b659)]
    #[bench::newline_run(args = (9usize), setup = setup_native_25ce554e87e5b659)]
    #[bench::alternating(args = (10usize), setup = setup_native_25ce554e87e5b659)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_25ce554e87e5b659)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_25ce554e87e5b659)]
    fn native_25ce554e87e5b659(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_25ce554e87e5b659"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_25ce554e87e5b659(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_25CE554E87E5B659,
        GROUP_NAME,
        "count_rust_a_z_a_z_25ce554e87e5b659"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_25ce554e87e5b659)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_25ce554e87e5b659)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_25ce554e87e5b659)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_25ce554e87e5b659)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_25ce554e87e5b659)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_25ce554e87e5b659)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_25ce554e87e5b659)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_25ce554e87e5b659)]
    #[bench::space_run(args = (8usize), setup = setup_rust_25ce554e87e5b659)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_25ce554e87e5b659)]
    #[bench::alternating(args = (10usize), setup = setup_rust_25ce554e87e5b659)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_25ce554e87e5b659)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_25ce554e87e5b659)]
    fn rust_25ce554e87e5b659(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_25ce554e87e5b659"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_25ce554e87e5b659(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_25CE554E87E5B659,
        GROUP_NAME,
        "count_rust_a_z_a_z_25ce554e87e5b659"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_25ce554e87e5b659)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_25ce554e87e5b659)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_25ce554e87e5b659)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_25ce554e87e5b659)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_25ce554e87e5b659)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_25ce554e87e5b659)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_25ce554e87e5b659)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_25ce554e87e5b659)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_25ce554e87e5b659)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_25ce554e87e5b659)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_25ce554e87e5b659)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_25ce554e87e5b659)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_25ce554e87e5b659)]
    fn reference_25ce554e87e5b659(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_25ce554e87e5b659"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1bc0737fd8182e29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1BC0737FD8182E29,
        GROUP_NAME,
        "count_rust_i_noresize_1bc0737fd8182e29"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1bc0737fd8182e29)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1bc0737fd8182e29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1bc0737fd8182e29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1bc0737fd8182e29)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1bc0737fd8182e29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1bc0737fd8182e29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1bc0737fd8182e29)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1bc0737fd8182e29)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1bc0737fd8182e29)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1bc0737fd8182e29)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1bc0737fd8182e29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1bc0737fd8182e29)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1bc0737fd8182e29)]
    fn rust_1bc0737fd8182e29(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1bc0737fd8182e29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1bc0737fd8182e29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1BC0737FD8182E29,
        GROUP_NAME,
        "count_rust_i_noresize_1bc0737fd8182e29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1bc0737fd8182e29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1bc0737fd8182e29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1bc0737fd8182e29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1bc0737fd8182e29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1bc0737fd8182e29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1bc0737fd8182e29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1bc0737fd8182e29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1bc0737fd8182e29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1bc0737fd8182e29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1bc0737fd8182e29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1bc0737fd8182e29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1bc0737fd8182e29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1bc0737fd8182e29)]
    fn reference_1bc0737fd8182e29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1bc0737fd8182e29"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c0cba680e726cd47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C0CBA680E726CD47, GROUP_NAME, "count_rust_0_9_c0cba680e726cd47")]
    #[bench::empty(args = (0usize), setup = setup_rust_c0cba680e726cd47)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c0cba680e726cd47)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c0cba680e726cd47)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c0cba680e726cd47)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c0cba680e726cd47)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c0cba680e726cd47)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c0cba680e726cd47)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c0cba680e726cd47)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c0cba680e726cd47)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c0cba680e726cd47)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c0cba680e726cd47)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c0cba680e726cd47)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c0cba680e726cd47)]
    fn rust_c0cba680e726cd47(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c0cba680e726cd47"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c0cba680e726cd47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C0CBA680E726CD47,
        GROUP_NAME,
        "count_rust_0_9_c0cba680e726cd47"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c0cba680e726cd47)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c0cba680e726cd47)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c0cba680e726cd47)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c0cba680e726cd47)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c0cba680e726cd47)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c0cba680e726cd47)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c0cba680e726cd47)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c0cba680e726cd47)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c0cba680e726cd47)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c0cba680e726cd47)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c0cba680e726cd47)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c0cba680e726cd47)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c0cba680e726cd47)]
    fn reference_c0cba680e726cd47(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c0cba680e726cd47"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b955bc9892773320(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B955BC9892773320,
        GROUP_NAME,
        "count_rust_pattern_b955bc9892773320"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b955bc9892773320)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b955bc9892773320)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b955bc9892773320)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b955bc9892773320)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b955bc9892773320)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b955bc9892773320)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b955bc9892773320)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b955bc9892773320)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b955bc9892773320)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b955bc9892773320)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b955bc9892773320)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b955bc9892773320)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b955bc9892773320)]
    fn rust_b955bc9892773320(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b955bc9892773320"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b955bc9892773320(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B955BC9892773320,
        GROUP_NAME,
        "count_rust_pattern_b955bc9892773320"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b955bc9892773320)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b955bc9892773320)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b955bc9892773320)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b955bc9892773320)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b955bc9892773320)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b955bc9892773320)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b955bc9892773320)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b955bc9892773320)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b955bc9892773320)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b955bc9892773320)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b955bc9892773320)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b955bc9892773320)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b955bc9892773320)]
    fn reference_b955bc9892773320(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b955bc9892773320"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2900f336afa4e9b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_2900F336AFA4E9B2, GROUP_NAME, "count_java_d_2900f336afa4e9b2")]
    #[bench::empty(args = (0usize), setup = setup_native_2900f336afa4e9b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2900f336afa4e9b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2900f336afa4e9b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2900f336afa4e9b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2900f336afa4e9b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2900f336afa4e9b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2900f336afa4e9b2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2900f336afa4e9b2)]
    #[bench::space_run(args = (8usize), setup = setup_native_2900f336afa4e9b2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2900f336afa4e9b2)]
    #[bench::alternating(args = (10usize), setup = setup_native_2900f336afa4e9b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2900f336afa4e9b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2900f336afa4e9b2)]
    fn native_2900f336afa4e9b2(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2900f336afa4e9b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2900f336afa4e9b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2900F336AFA4E9B2, GROUP_NAME, "count_rust_d_2900f336afa4e9b2")]
    #[bench::empty(args = (0usize), setup = setup_rust_2900f336afa4e9b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2900f336afa4e9b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2900f336afa4e9b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2900f336afa4e9b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2900f336afa4e9b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2900f336afa4e9b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2900f336afa4e9b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2900f336afa4e9b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2900f336afa4e9b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2900f336afa4e9b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2900f336afa4e9b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2900f336afa4e9b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2900f336afa4e9b2)]
    fn rust_2900f336afa4e9b2(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2900f336afa4e9b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2900f336afa4e9b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2900F336AFA4E9B2,
        GROUP_NAME,
        "count_rust_d_2900f336afa4e9b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2900f336afa4e9b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2900f336afa4e9b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2900f336afa4e9b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2900f336afa4e9b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2900f336afa4e9b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2900f336afa4e9b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2900f336afa4e9b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2900f336afa4e9b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2900f336afa4e9b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2900f336afa4e9b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2900f336afa4e9b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2900f336afa4e9b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2900f336afa4e9b2)]
    fn reference_2900f336afa4e9b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2900f336afa4e9b2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_25127991937baaaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_25127991937BAAAF,
        GROUP_NAME,
        "count_java_2_1_0_9_25127991937baaaf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_25127991937baaaf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_25127991937baaaf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_25127991937baaaf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_25127991937baaaf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_25127991937baaaf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_25127991937baaaf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_25127991937baaaf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_25127991937baaaf)]
    #[bench::space_run(args = (8usize), setup = setup_native_25127991937baaaf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_25127991937baaaf)]
    #[bench::alternating(args = (10usize), setup = setup_native_25127991937baaaf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_25127991937baaaf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_25127991937baaaf)]
    fn native_25127991937baaaf(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_25127991937baaaf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_25127991937baaaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_25127991937BAAAF,
        GROUP_NAME,
        "count_rust_2_1_0_9_25127991937baaaf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_25127991937baaaf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_25127991937baaaf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_25127991937baaaf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_25127991937baaaf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_25127991937baaaf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_25127991937baaaf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_25127991937baaaf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_25127991937baaaf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_25127991937baaaf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_25127991937baaaf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_25127991937baaaf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_25127991937baaaf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_25127991937baaaf)]
    fn rust_25127991937baaaf(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_25127991937baaaf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_25127991937baaaf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_25127991937BAAAF,
        GROUP_NAME,
        "count_rust_2_1_0_9_25127991937baaaf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_25127991937baaaf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_25127991937baaaf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_25127991937baaaf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_25127991937baaaf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_25127991937baaaf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_25127991937baaaf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_25127991937baaaf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_25127991937baaaf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_25127991937baaaf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_25127991937baaaf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_25127991937baaaf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_25127991937baaaf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_25127991937baaaf)]
    fn reference_25127991937baaaf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_25127991937baaaf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_89494038fcad2b57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_89494038FCAD2B57,
        GROUP_NAME,
        "count_java_rtsp_d_d_89494038fcad2b57"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_89494038fcad2b57)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_89494038fcad2b57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_89494038fcad2b57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_89494038fcad2b57)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_89494038fcad2b57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_89494038fcad2b57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_89494038fcad2b57)]
    #[bench::zero_run(args = (7usize), setup = setup_native_89494038fcad2b57)]
    #[bench::space_run(args = (8usize), setup = setup_native_89494038fcad2b57)]
    #[bench::newline_run(args = (9usize), setup = setup_native_89494038fcad2b57)]
    #[bench::alternating(args = (10usize), setup = setup_native_89494038fcad2b57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_89494038fcad2b57)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_89494038fcad2b57)]
    fn native_89494038fcad2b57(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_89494038fcad2b57"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_89494038fcad2b57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_89494038FCAD2B57,
        GROUP_NAME,
        "count_rust_rtsp_d_d_89494038fcad2b57"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_89494038fcad2b57)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_89494038fcad2b57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_89494038fcad2b57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_89494038fcad2b57)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_89494038fcad2b57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_89494038fcad2b57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_89494038fcad2b57)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_89494038fcad2b57)]
    #[bench::space_run(args = (8usize), setup = setup_rust_89494038fcad2b57)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_89494038fcad2b57)]
    #[bench::alternating(args = (10usize), setup = setup_rust_89494038fcad2b57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_89494038fcad2b57)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_89494038fcad2b57)]
    fn rust_89494038fcad2b57(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_89494038fcad2b57"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_89494038fcad2b57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_89494038FCAD2B57,
        GROUP_NAME,
        "count_rust_rtsp_d_d_89494038fcad2b57"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_89494038fcad2b57)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_89494038fcad2b57)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_89494038fcad2b57)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_89494038fcad2b57)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_89494038fcad2b57)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_89494038fcad2b57)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_89494038fcad2b57)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_89494038fcad2b57)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_89494038fcad2b57)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_89494038fcad2b57)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_89494038fcad2b57)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_89494038fcad2b57)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_89494038fcad2b57)]
    fn reference_89494038fcad2b57(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_89494038fcad2b57"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cd15faf69e13e4b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CD15FAF69E13E4B0,
        GROUP_NAME,
        "count_java_icu_license_icu_1_cd15faf69e13e4b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cd15faf69e13e4b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cd15faf69e13e4b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cd15faf69e13e4b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cd15faf69e13e4b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cd15faf69e13e4b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cd15faf69e13e4b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cd15faf69e13e4b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cd15faf69e13e4b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_cd15faf69e13e4b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cd15faf69e13e4b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_cd15faf69e13e4b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cd15faf69e13e4b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cd15faf69e13e4b0)]
    fn native_cd15faf69e13e4b0(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cd15faf69e13e4b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd15faf69e13e4b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CD15FAF69E13E4B0,
        GROUP_NAME,
        "count_rust_icu_license_icu_1_cd15faf69e13e4b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cd15faf69e13e4b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd15faf69e13e4b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd15faf69e13e4b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd15faf69e13e4b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd15faf69e13e4b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd15faf69e13e4b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd15faf69e13e4b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd15faf69e13e4b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd15faf69e13e4b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd15faf69e13e4b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd15faf69e13e4b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd15faf69e13e4b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd15faf69e13e4b0)]
    fn rust_cd15faf69e13e4b0(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd15faf69e13e4b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd15faf69e13e4b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD15FAF69E13E4B0,
        GROUP_NAME,
        "count_rust_icu_license_icu_1_cd15faf69e13e4b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd15faf69e13e4b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd15faf69e13e4b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd15faf69e13e4b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd15faf69e13e4b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd15faf69e13e4b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd15faf69e13e4b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd15faf69e13e4b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd15faf69e13e4b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd15faf69e13e4b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd15faf69e13e4b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd15faf69e13e4b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd15faf69e13e4b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd15faf69e13e4b0)]
    fn reference_cd15faf69e13e4b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd15faf69e13e4b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0051ffb650daadf2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0051FFB650DAADF2,
        GROUP_NAME,
        "count_rust_a_z0_9_0051ffb650daadf2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0051ffb650daadf2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0051ffb650daadf2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0051ffb650daadf2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0051ffb650daadf2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0051ffb650daadf2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0051ffb650daadf2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0051ffb650daadf2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0051ffb650daadf2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0051ffb650daadf2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0051ffb650daadf2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0051ffb650daadf2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0051ffb650daadf2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0051ffb650daadf2)]
    fn rust_0051ffb650daadf2(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0051ffb650daadf2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0051ffb650daadf2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0051FFB650DAADF2,
        GROUP_NAME,
        "count_rust_a_z0_9_0051ffb650daadf2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0051ffb650daadf2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0051ffb650daadf2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0051ffb650daadf2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0051ffb650daadf2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0051ffb650daadf2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0051ffb650daadf2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0051ffb650daadf2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0051ffb650daadf2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0051ffb650daadf2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0051ffb650daadf2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0051ffb650daadf2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0051ffb650daadf2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0051ffb650daadf2)]
    fn reference_0051ffb650daadf2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0051ffb650daadf2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3424f4c9423e5e64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3424F4C9423E5E64,
        GROUP_NAME,
        "count_rust_a_za_z0_9_3424f4c9423e5e64"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3424f4c9423e5e64)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3424f4c9423e5e64)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3424f4c9423e5e64)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3424f4c9423e5e64)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3424f4c9423e5e64)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3424f4c9423e5e64)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3424f4c9423e5e64)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3424f4c9423e5e64)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3424f4c9423e5e64)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3424f4c9423e5e64)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3424f4c9423e5e64)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3424f4c9423e5e64)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3424f4c9423e5e64)]
    fn rust_3424f4c9423e5e64(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3424f4c9423e5e64"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3424f4c9423e5e64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3424F4C9423E5E64,
        GROUP_NAME,
        "count_rust_a_za_z0_9_3424f4c9423e5e64"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3424f4c9423e5e64)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3424f4c9423e5e64)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3424f4c9423e5e64)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3424f4c9423e5e64)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3424f4c9423e5e64)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3424f4c9423e5e64)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3424f4c9423e5e64)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3424f4c9423e5e64)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3424f4c9423e5e64)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3424f4c9423e5e64)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3424f4c9423e5e64)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3424f4c9423e5e64)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3424f4c9423e5e64)]
    fn reference_3424f4c9423e5e64(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3424f4c9423e5e64"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4092e076c5acefca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4092E076C5ACEFCA,
        GROUP_NAME,
        "count_java_p_cntrl_4092e076c5acefca"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4092e076c5acefca)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4092e076c5acefca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4092e076c5acefca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4092e076c5acefca)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4092e076c5acefca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4092e076c5acefca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4092e076c5acefca)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4092e076c5acefca)]
    #[bench::space_run(args = (8usize), setup = setup_native_4092e076c5acefca)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4092e076c5acefca)]
    #[bench::alternating(args = (10usize), setup = setup_native_4092e076c5acefca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4092e076c5acefca)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4092e076c5acefca)]
    fn native_4092e076c5acefca(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4092e076c5acefca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4092e076c5acefca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4092E076C5ACEFCA,
        GROUP_NAME,
        "count_rust_p_cntrl_4092e076c5acefca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4092e076c5acefca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4092e076c5acefca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4092e076c5acefca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4092e076c5acefca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4092e076c5acefca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4092e076c5acefca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4092e076c5acefca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4092e076c5acefca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4092e076c5acefca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4092e076c5acefca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4092e076c5acefca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4092e076c5acefca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4092e076c5acefca)]
    fn rust_4092e076c5acefca(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4092e076c5acefca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4092e076c5acefca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4092E076C5ACEFCA,
        GROUP_NAME,
        "count_rust_p_cntrl_4092e076c5acefca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4092e076c5acefca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4092e076c5acefca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4092e076c5acefca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4092e076c5acefca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4092e076c5acefca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4092e076c5acefca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4092e076c5acefca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4092e076c5acefca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4092e076c5acefca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4092e076c5acefca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4092e076c5acefca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4092e076c5acefca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4092e076c5acefca)]
    fn reference_4092e076c5acefca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4092e076c5acefca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_61fd0772afc7ccac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_61FD0772AFC7CCAC, GROUP_NAME, "count_rust_a_z_61fd0772afc7ccac")]
    #[bench::empty(args = (0usize), setup = setup_rust_61fd0772afc7ccac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_61fd0772afc7ccac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_61fd0772afc7ccac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_61fd0772afc7ccac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_61fd0772afc7ccac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_61fd0772afc7ccac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_61fd0772afc7ccac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_61fd0772afc7ccac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_61fd0772afc7ccac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_61fd0772afc7ccac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_61fd0772afc7ccac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_61fd0772afc7ccac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_61fd0772afc7ccac)]
    fn rust_61fd0772afc7ccac(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_61fd0772afc7ccac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_61fd0772afc7ccac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_61FD0772AFC7CCAC,
        GROUP_NAME,
        "count_rust_a_z_61fd0772afc7ccac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_61fd0772afc7ccac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_61fd0772afc7ccac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_61fd0772afc7ccac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_61fd0772afc7ccac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_61fd0772afc7ccac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_61fd0772afc7ccac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_61fd0772afc7ccac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_61fd0772afc7ccac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_61fd0772afc7ccac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_61fd0772afc7ccac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_61fd0772afc7ccac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_61fd0772afc7ccac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_61fd0772afc7ccac)]
    fn reference_61fd0772afc7ccac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_61fd0772afc7ccac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d359db1044787a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9D359DB1044787A3, GROUP_NAME, "count_rust_p_cc_9d359db1044787a3")]
    #[bench::empty(args = (0usize), setup = setup_rust_9d359db1044787a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d359db1044787a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d359db1044787a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d359db1044787a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d359db1044787a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d359db1044787a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d359db1044787a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d359db1044787a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d359db1044787a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d359db1044787a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d359db1044787a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d359db1044787a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d359db1044787a3)]
    fn rust_9d359db1044787a3(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d359db1044787a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d359db1044787a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D359DB1044787A3,
        GROUP_NAME,
        "count_rust_p_cc_9d359db1044787a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d359db1044787a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d359db1044787a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d359db1044787a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d359db1044787a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d359db1044787a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d359db1044787a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d359db1044787a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d359db1044787a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d359db1044787a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d359db1044787a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d359db1044787a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d359db1044787a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d359db1044787a3)]
    fn reference_9d359db1044787a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d359db1044787a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a2824a8db5e03c88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A2824A8DB5E03C88,
        GROUP_NAME,
        "count_rust_a_za_z1_9_a2824a8db5e03c88"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a2824a8db5e03c88)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a2824a8db5e03c88)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a2824a8db5e03c88)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a2824a8db5e03c88)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a2824a8db5e03c88)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a2824a8db5e03c88)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a2824a8db5e03c88)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a2824a8db5e03c88)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a2824a8db5e03c88)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a2824a8db5e03c88)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a2824a8db5e03c88)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a2824a8db5e03c88)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a2824a8db5e03c88)]
    fn rust_a2824a8db5e03c88(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a2824a8db5e03c88"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2824a8db5e03c88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2824A8DB5E03C88,
        GROUP_NAME,
        "count_rust_a_za_z1_9_a2824a8db5e03c88"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2824a8db5e03c88)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2824a8db5e03c88)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2824a8db5e03c88)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2824a8db5e03c88)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2824a8db5e03c88)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2824a8db5e03c88)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2824a8db5e03c88)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2824a8db5e03c88)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2824a8db5e03c88)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2824a8db5e03c88)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2824a8db5e03c88)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2824a8db5e03c88)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2824a8db5e03c88)]
    fn reference_a2824a8db5e03c88(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2824a8db5e03c88"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b925020c61ebab4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B925020C61EBAB4E,
        GROUP_NAME,
        "count_java_t_n_r_s_b925020c61ebab4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b925020c61ebab4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b925020c61ebab4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b925020c61ebab4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b925020c61ebab4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b925020c61ebab4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b925020c61ebab4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b925020c61ebab4e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b925020c61ebab4e)]
    #[bench::space_run(args = (8usize), setup = setup_native_b925020c61ebab4e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b925020c61ebab4e)]
    #[bench::alternating(args = (10usize), setup = setup_native_b925020c61ebab4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b925020c61ebab4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b925020c61ebab4e)]
    fn native_b925020c61ebab4e(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b925020c61ebab4e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b925020c61ebab4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B925020C61EBAB4E,
        GROUP_NAME,
        "count_rust_t_n_r_s_b925020c61ebab4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b925020c61ebab4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b925020c61ebab4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b925020c61ebab4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b925020c61ebab4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b925020c61ebab4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b925020c61ebab4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b925020c61ebab4e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b925020c61ebab4e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b925020c61ebab4e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b925020c61ebab4e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b925020c61ebab4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b925020c61ebab4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b925020c61ebab4e)]
    fn rust_b925020c61ebab4e(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b925020c61ebab4e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b925020c61ebab4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B925020C61EBAB4E,
        GROUP_NAME,
        "count_rust_t_n_r_s_b925020c61ebab4e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b925020c61ebab4e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b925020c61ebab4e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b925020c61ebab4e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b925020c61ebab4e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b925020c61ebab4e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b925020c61ebab4e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b925020c61ebab4e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b925020c61ebab4e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b925020c61ebab4e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b925020c61ebab4e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b925020c61ebab4e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b925020c61ebab4e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b925020c61ebab4e)]
    fn reference_b925020c61ebab4e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b925020c61ebab4e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d7ae2e9c745d3174(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_D7AE2E9C745D3174, GROUP_NAME, "count_java_s_d_d7ae2e9c745d3174")]
    #[bench::empty(args = (0usize), setup = setup_native_d7ae2e9c745d3174)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d7ae2e9c745d3174)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d7ae2e9c745d3174)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d7ae2e9c745d3174)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d7ae2e9c745d3174)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d7ae2e9c745d3174)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d7ae2e9c745d3174)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d7ae2e9c745d3174)]
    #[bench::space_run(args = (8usize), setup = setup_native_d7ae2e9c745d3174)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d7ae2e9c745d3174)]
    #[bench::alternating(args = (10usize), setup = setup_native_d7ae2e9c745d3174)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d7ae2e9c745d3174)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d7ae2e9c745d3174)]
    fn native_d7ae2e9c745d3174(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d7ae2e9c745d3174"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d7ae2e9c745d3174(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D7AE2E9C745D3174, GROUP_NAME, "count_rust_s_d_d7ae2e9c745d3174")]
    #[bench::empty(args = (0usize), setup = setup_rust_d7ae2e9c745d3174)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d7ae2e9c745d3174)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d7ae2e9c745d3174)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d7ae2e9c745d3174)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d7ae2e9c745d3174)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d7ae2e9c745d3174)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d7ae2e9c745d3174)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d7ae2e9c745d3174)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d7ae2e9c745d3174)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d7ae2e9c745d3174)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d7ae2e9c745d3174)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d7ae2e9c745d3174)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d7ae2e9c745d3174)]
    fn rust_d7ae2e9c745d3174(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d7ae2e9c745d3174"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d7ae2e9c745d3174(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D7AE2E9C745D3174,
        GROUP_NAME,
        "count_rust_s_d_d7ae2e9c745d3174"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d7ae2e9c745d3174)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d7ae2e9c745d3174)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d7ae2e9c745d3174)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d7ae2e9c745d3174)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d7ae2e9c745d3174)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d7ae2e9c745d3174)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d7ae2e9c745d3174)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d7ae2e9c745d3174)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d7ae2e9c745d3174)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d7ae2e9c745d3174)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d7ae2e9c745d3174)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d7ae2e9c745d3174)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d7ae2e9c745d3174)]
    fn reference_d7ae2e9c745d3174(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d7ae2e9c745d3174"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fcd9afeaef6efcfd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_FCD9AFEAEF6EFCFD, GROUP_NAME, "count_java_d_fcd9afeaef6efcfd")]
    #[bench::empty(args = (0usize), setup = setup_native_fcd9afeaef6efcfd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fcd9afeaef6efcfd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fcd9afeaef6efcfd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fcd9afeaef6efcfd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fcd9afeaef6efcfd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fcd9afeaef6efcfd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fcd9afeaef6efcfd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fcd9afeaef6efcfd)]
    #[bench::space_run(args = (8usize), setup = setup_native_fcd9afeaef6efcfd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fcd9afeaef6efcfd)]
    #[bench::alternating(args = (10usize), setup = setup_native_fcd9afeaef6efcfd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fcd9afeaef6efcfd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fcd9afeaef6efcfd)]
    fn native_fcd9afeaef6efcfd(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fcd9afeaef6efcfd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fcd9afeaef6efcfd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FCD9AFEAEF6EFCFD, GROUP_NAME, "count_rust_d_fcd9afeaef6efcfd")]
    #[bench::empty(args = (0usize), setup = setup_rust_fcd9afeaef6efcfd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fcd9afeaef6efcfd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fcd9afeaef6efcfd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fcd9afeaef6efcfd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fcd9afeaef6efcfd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fcd9afeaef6efcfd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fcd9afeaef6efcfd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fcd9afeaef6efcfd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fcd9afeaef6efcfd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fcd9afeaef6efcfd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fcd9afeaef6efcfd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fcd9afeaef6efcfd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fcd9afeaef6efcfd)]
    fn rust_fcd9afeaef6efcfd(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fcd9afeaef6efcfd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fcd9afeaef6efcfd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FCD9AFEAEF6EFCFD,
        GROUP_NAME,
        "count_rust_d_fcd9afeaef6efcfd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fcd9afeaef6efcfd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fcd9afeaef6efcfd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fcd9afeaef6efcfd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fcd9afeaef6efcfd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fcd9afeaef6efcfd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fcd9afeaef6efcfd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fcd9afeaef6efcfd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fcd9afeaef6efcfd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fcd9afeaef6efcfd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fcd9afeaef6efcfd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fcd9afeaef6efcfd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fcd9afeaef6efcfd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fcd9afeaef6efcfd)]
    fn reference_fcd9afeaef6efcfd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fcd9afeaef6efcfd"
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
                criterion::BenchmarkId::new(NATIVE_2E2C1FA786FB3B44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2e2c1fa786fb3b44(regime);
                    bencher.iter(|| native_2e2c1fa786fb3b44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E2C1FA786FB3B44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e2c1fa786fb3b44(regime);
                    bencher.iter(|| rust_2e2c1fa786fb3b44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E2C1FA786FB3B44.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e2c1fa786fb3b44(regime);
                    bencher.iter(|| reference_2e2c1fa786fb3b44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9C9123ACFA1B9387.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9c9123acfa1b9387(regime);
                    bencher.iter(|| native_9c9123acfa1b9387(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9C9123ACFA1B9387.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9c9123acfa1b9387(regime);
                    bencher.iter(|| rust_9c9123acfa1b9387(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9C9123ACFA1B9387.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9c9123acfa1b9387(regime);
                    bencher.iter(|| reference_9c9123acfa1b9387(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C449404A339E7748.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c449404a339e7748(regime);
                    bencher.iter(|| native_c449404a339e7748(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C449404A339E7748.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c449404a339e7748(regime);
                    bencher.iter(|| rust_c449404a339e7748(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C449404A339E7748.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c449404a339e7748(regime);
                    bencher.iter(|| reference_c449404a339e7748(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_25CE554E87E5B659.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_25ce554e87e5b659(regime);
                    bencher.iter(|| native_25ce554e87e5b659(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_25CE554E87E5B659.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_25ce554e87e5b659(regime);
                    bencher.iter(|| rust_25ce554e87e5b659(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_25CE554E87E5B659.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_25ce554e87e5b659(regime);
                    bencher.iter(|| reference_25ce554e87e5b659(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1BC0737FD8182E29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1bc0737fd8182e29(regime);
                    bencher.iter(|| rust_1bc0737fd8182e29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1BC0737FD8182E29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1bc0737fd8182e29(regime);
                    bencher.iter(|| reference_1bc0737fd8182e29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C0CBA680E726CD47.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c0cba680e726cd47(regime);
                    bencher.iter(|| rust_c0cba680e726cd47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C0CBA680E726CD47.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c0cba680e726cd47(regime);
                    bencher.iter(|| reference_c0cba680e726cd47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B955BC9892773320.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b955bc9892773320(regime);
                    bencher.iter(|| rust_b955bc9892773320(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B955BC9892773320.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b955bc9892773320(regime);
                    bencher.iter(|| reference_b955bc9892773320(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2900F336AFA4E9B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2900f336afa4e9b2(regime);
                    bencher.iter(|| native_2900f336afa4e9b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2900F336AFA4E9B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2900f336afa4e9b2(regime);
                    bencher.iter(|| rust_2900f336afa4e9b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2900F336AFA4E9B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2900f336afa4e9b2(regime);
                    bencher.iter(|| reference_2900f336afa4e9b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_25127991937BAAAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_25127991937baaaf(regime);
                    bencher.iter(|| native_25127991937baaaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_25127991937BAAAF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_25127991937baaaf(regime);
                    bencher.iter(|| rust_25127991937baaaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_25127991937BAAAF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_25127991937baaaf(regime);
                    bencher.iter(|| reference_25127991937baaaf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_89494038FCAD2B57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_89494038fcad2b57(regime);
                    bencher.iter(|| native_89494038fcad2b57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_89494038FCAD2B57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_89494038fcad2b57(regime);
                    bencher.iter(|| rust_89494038fcad2b57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_89494038FCAD2B57.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_89494038fcad2b57(regime);
                    bencher.iter(|| reference_89494038fcad2b57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CD15FAF69E13E4B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cd15faf69e13e4b0(regime);
                    bencher.iter(|| native_cd15faf69e13e4b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD15FAF69E13E4B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd15faf69e13e4b0(regime);
                    bencher.iter(|| rust_cd15faf69e13e4b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD15FAF69E13E4B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd15faf69e13e4b0(regime);
                    bencher.iter(|| reference_cd15faf69e13e4b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0051FFB650DAADF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0051ffb650daadf2(regime);
                    bencher.iter(|| rust_0051ffb650daadf2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0051FFB650DAADF2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0051ffb650daadf2(regime);
                    bencher.iter(|| reference_0051ffb650daadf2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3424F4C9423E5E64.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3424f4c9423e5e64(regime);
                    bencher.iter(|| rust_3424f4c9423e5e64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3424F4C9423E5E64.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3424f4c9423e5e64(regime);
                    bencher.iter(|| reference_3424f4c9423e5e64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4092E076C5ACEFCA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4092e076c5acefca(regime);
                    bencher.iter(|| native_4092e076c5acefca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4092E076C5ACEFCA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4092e076c5acefca(regime);
                    bencher.iter(|| rust_4092e076c5acefca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4092E076C5ACEFCA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4092e076c5acefca(regime);
                    bencher.iter(|| reference_4092e076c5acefca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_61FD0772AFC7CCAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_61fd0772afc7ccac(regime);
                    bencher.iter(|| rust_61fd0772afc7ccac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_61FD0772AFC7CCAC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_61fd0772afc7ccac(regime);
                    bencher.iter(|| reference_61fd0772afc7ccac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D359DB1044787A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d359db1044787a3(regime);
                    bencher.iter(|| rust_9d359db1044787a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D359DB1044787A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d359db1044787a3(regime);
                    bencher.iter(|| reference_9d359db1044787a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A2824A8DB5E03C88.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a2824a8db5e03c88(regime);
                    bencher.iter(|| rust_a2824a8db5e03c88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2824A8DB5E03C88.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2824a8db5e03c88(regime);
                    bencher.iter(|| reference_a2824a8db5e03c88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B925020C61EBAB4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b925020c61ebab4e(regime);
                    bencher.iter(|| native_b925020c61ebab4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B925020C61EBAB4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b925020c61ebab4e(regime);
                    bencher.iter(|| rust_b925020c61ebab4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B925020C61EBAB4E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b925020c61ebab4e(regime);
                    bencher.iter(|| reference_b925020c61ebab4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D7AE2E9C745D3174.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d7ae2e9c745d3174(regime);
                    bencher.iter(|| native_d7ae2e9c745d3174(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D7AE2E9C745D3174.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d7ae2e9c745d3174(regime);
                    bencher.iter(|| rust_d7ae2e9c745d3174(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D7AE2E9C745D3174.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d7ae2e9c745d3174(regime);
                    bencher.iter(|| reference_d7ae2e9c745d3174(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FCD9AFEAEF6EFCFD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fcd9afeaef6efcfd(regime);
                    bencher.iter(|| native_fcd9afeaef6efcfd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FCD9AFEAEF6EFCFD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fcd9afeaef6efcfd(regime);
                    bencher.iter(|| rust_fcd9afeaef6efcfd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FCD9AFEAEF6EFCFD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fcd9afeaef6efcfd(regime);
                    bencher.iter(|| reference_fcd9afeaef6efcfd(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_2E2C1FA786FB3B44 , RUST_2E2C1FA786FB3B44 , REFERENCE_2E2C1FA786FB3B44 , NATIVE_9C9123ACFA1B9387 , RUST_9C9123ACFA1B9387 , REFERENCE_9C9123ACFA1B9387 , NATIVE_C449404A339E7748 , RUST_C449404A339E7748 , REFERENCE_C449404A339E7748 , NATIVE_25CE554E87E5B659 , RUST_25CE554E87E5B659 , REFERENCE_25CE554E87E5B659 , RUST_1BC0737FD8182E29 , REFERENCE_1BC0737FD8182E29 , RUST_C0CBA680E726CD47 , REFERENCE_C0CBA680E726CD47 , RUST_B955BC9892773320 , REFERENCE_B955BC9892773320 , NATIVE_2900F336AFA4E9B2 , RUST_2900F336AFA4E9B2 , REFERENCE_2900F336AFA4E9B2 , NATIVE_25127991937BAAAF , RUST_25127991937BAAAF , REFERENCE_25127991937BAAAF , NATIVE_89494038FCAD2B57 , RUST_89494038FCAD2B57 , REFERENCE_89494038FCAD2B57 , NATIVE_CD15FAF69E13E4B0 , RUST_CD15FAF69E13E4B0 , REFERENCE_CD15FAF69E13E4B0 , RUST_0051FFB650DAADF2 , REFERENCE_0051FFB650DAADF2 , RUST_3424F4C9423E5E64 , REFERENCE_3424F4C9423E5E64 , NATIVE_4092E076C5ACEFCA , RUST_4092E076C5ACEFCA , REFERENCE_4092E076C5ACEFCA , RUST_61FD0772AFC7CCAC , REFERENCE_61FD0772AFC7CCAC , RUST_9D359DB1044787A3 , REFERENCE_9D359DB1044787A3 , RUST_A2824A8DB5E03C88 , REFERENCE_A2824A8DB5E03C88 , NATIVE_B925020C61EBAB4E , RUST_B925020C61EBAB4E , REFERENCE_B925020C61EBAB4E , NATIVE_D7AE2E9C745D3174 , RUST_D7AE2E9C745D3174 , REFERENCE_D7AE2E9C745D3174 , NATIVE_FCD9AFEAEF6EFCFD , RUST_FCD9AFEAEF6EFCFD , REFERENCE_FCD9AFEAEF6EFCFD] , } , } ,);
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
