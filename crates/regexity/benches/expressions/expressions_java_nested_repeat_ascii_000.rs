//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_nested_repeat_ascii_000";
regexity::regex!(
    Native0,
    "(\\{[0-9A-Fa-f]+,[0-9A-Fa-f]+})(,\\{[0-9A-Fa-f]+,[0-9A-Fa-f]+})*",
    dialect = Java
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(\\{[0-9A-Fa-f]+,[0-9A-Fa-f]+})(,\\{[0-9A-Fa-f]+,[0-9A-Fa-f]+})*",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "([A-Z+]+)(\\(([0-9]+)?\\))?", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "([A-Z+]+)(\\(([0-9]+)?\\))?", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "([-+]?)P(?:([-+]?[0-9]+)D)?(T(?:([-+]?[0-9]+)H)?(?:([-+]?[0-9]+)M)?(?:([-+]?[0-9]+)(?:[.,]([0-9]{0,9}))?S)?)?",
    dialect = Java
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "([-+]?)P(?:([-+]?[0-9]+)D)?(T(?:([-+]?[0-9]+)H)?(?:([-+]?[0-9]+)M)?(?:([-+]?[0-9]+)(?:[.,]([0-9]{0,9}))?S)?)?",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "([-+]?)P(?:([-+]?[0-9]+)Y)?(?:([-+]?[0-9]+)M)?(?:([-+]?[0-9]+)W)?(?:([-+]?[0-9]+)D)?",
    dialect = Java
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "([-+]?)P(?:([-+]?[0-9]+)Y)?(?:([-+]?[0-9]+)M)?(?:([-+]?[0-9]+)W)?(?:([-+]?[0-9]+)D)?",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "[a-zA-Z0-9](?:[a-zA-Z0-9\\-.]*[a-zA-Z0-9])?",
    dialect = Java
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "[a-zA-Z0-9](?:[a-zA-Z0-9\\-.]*[a-zA-Z0-9])?",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "[a-zA-Z0-9](?:[a-zA-Z0-9._:-]*[a-zA-Z0-9])?",
    dialect = Java
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "[a-zA-Z0-9](?:[a-zA-Z0-9._:-]*[a-zA-Z0-9])?",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "[a-z0-9](?:[a-z0-9_\\-\\.]*[a-z0-9])?",
    dialect = Java
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "[a-z0-9](?:[a-z0-9_\\-\\.]*[a-z0-9])?",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "[-a-z0-9_]+(\\.[-a-z0-9_]+)+", dialect = Java);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "[-a-z0-9_]+(\\.[-a-z0-9_]+)+", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "[aA-zZ]+(?:[aA-zZ0-9-]+)*[aA-zZ0-9]",
    dialect = Java
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "[aA-zZ]+(?:[aA-zZ0-9-]+)*[aA-zZ0-9]", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "[-\\\\'A-Z\\.a-z ]+( \\([-A-Za-z 0-9]+\\))?",
    dialect = Java
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "[-\\\\'A-Z\\.a-z ]+( \\([-A-Za-z 0-9]+\\))?",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "[a-fA-F0-9]{8}(-[a-fA-F0-9]{4}){3}-[a-fA-F0-9]{12}",
    dialect = Java
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "[a-fA-F0-9]{8}(-[a-fA-F0-9]{4}){3}-[a-fA-F0-9]{12}",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "[-+]?(\\.[0-9]+|[0-9]+(\\.[0-9]*)?)([eE][-+]?[0-9]+)?",
    dialect = Java
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "[-+]?(\\.[0-9]+|[0-9]+(\\.[0-9]*)?)([eE][-+]?[0-9]+)?",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "[+-]?(?:(?:[0-9]+(?:\\.[0-9]*)?)|\\.[0-9]+)",
    dialect = Java
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "[+-]?(?:(?:[0-9]+(?:\\.[0-9]*)?)|\\.[0-9]+)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "-?(0|[1-9][0-9]*)(\\.[0-9]+)?([eE][+-]?[0-9]+)?",
    dialect = Java
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "-?(0|[1-9][0-9]*)(\\.[0-9]+)?([eE][+-]?[0-9]+)?",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "-?(?:0|[1-9][0-9]*)(?:\\.[0-9]+)?(?:[eE][-+]?[0-9]+)?",
    dialect = Java
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "-?(?:0|[1-9][0-9]*)(?:\\.[0-9]+)?(?:[eE][-+]?[0-9]+)?",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "# flags: ([a-z\\-]+(, ([a-z\\-]+))*)",
    dialect = Java
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "# flags: ([a-z\\-]+(, ([a-z\\-]+))*)",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "/(he(lp?)?|\\?) ", dialect = Java);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "/(he(lp?)?|\\?) ", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "-Xms[0-9]+[kKmMgGtT]?+", dialect = Java);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "-Xms[0-9]+[kKmMgGtT]?+", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "-Xmx[0-9]+[kKmMgGtT]?+", dialect = Java);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "-Xmx[0-9]+[kKmMgGtT]?+", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "(?:#(?:[0-9a-fA-F]{3}(?:[0-9a-fA-F]{3})?))",
    dialect = Java
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "(?:#(?:[0-9a-fA-F]{3}(?:[0-9a-fA-F]{3})?))",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "(?:\\+([0-9a-zA-Z-]+(?:\\.[0-9a-zA-Z-]+)*))?",
    dialect = Java
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "(?:\\+([0-9a-zA-Z-]+(?:\\.[0-9a-zA-Z-]+)*))?",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\r?+\\n|\\r", dialect = Java);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\r?+\\n|\\r", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
static ENTRIES: [support::Entry; 22usize] = [
    support::Entry {
        local: 0usize,
        index: 2879usize,
        id: "d097a54be7100c6d",
        pattern: "(\\{[0-9A-Fa-f]+,[0-9A-Fa-f]+})(,\\{[0-9A-Fa-f]+,[0-9A-Fa-f]+})*",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.base/share/classes/sun/security/ssl/PredefinedDHParameterSpecs.java",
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
        index: 2357usize,
        id: "78516ab979b56a7e",
        pattern: "([A-Z+]+)(\\(([0-9]+)?\\))?",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/fs/impl/prefetch/BlockOperations.java",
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
        index: 2301usize,
        id: "7813a69a5f573d9e",
        pattern: "([-+]?)P(?:([-+]?[0-9]+)D)?(T(?:([-+]?[0-9]+)H)?(?:([-+]?[0-9]+)M)?(?:([-+]?[0-9]+)(?:[.,]([0-9]{0,9}))?S)?)?",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.base/share/classes/java/time/Duration.java",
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
        index: 2302usize,
        id: "b504f009dcd40f9c",
        pattern: "([-+]?)P(?:([-+]?[0-9]+)Y)?(?:([-+]?[0-9]+)M)?(?:([-+]?[0-9]+)W)?(?:([-+]?[0-9]+)D)?",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.base/share/classes/java/time/Period.java",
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
        index: 6162usize,
        id: "3e54950bd08ade65",
        pattern: "[a-zA-Z0-9](?:[a-zA-Z0-9\\-.]*[a-zA-Z0-9])?",
        engine: "Java Pattern",
        url: "https://github.com/apache/kafka/blob/74e37d733b9515823c5100ce30ad1211f25a6b3f/clients/src/main/java/org/apache/kafka/common/requests/ApiVersionsRequest.java",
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
        index: 6161usize,
        id: "84e71f0217827dec",
        pattern: "[a-zA-Z0-9](?:[a-zA-Z0-9._:-]*[a-zA-Z0-9])?",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/server/src/main/java/org/elasticsearch/index/SliceIndexing.java",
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
        index: 6134usize,
        id: "e9129b229f33ab50",
        pattern: "[a-z0-9](?:[a-z0-9_\\-\\.]*[a-z0-9])?",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/core/src/main/java/org/elasticsearch/xpack/core/ml/utils/MlStrings.java",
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
        index: 5448usize,
        id: "e175b50d5bca8529",
        pattern: "[-a-z0-9_]+(\\.[-a-z0-9_]+)+",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/server/src/main/java/org/elasticsearch/common/cli/EnvironmentAwareCommand.java",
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
        index: 6210usize,
        id: "ef003a0eea66f23b",
        pattern: "[aA-zZ]+(?:[aA-zZ0-9-]+)*[aA-zZ0-9]",
        engine: "Kotlin Regex (Java Pattern)",
        url: "https://github.com/detekt/detekt/blob/c2c51eabd00d0baa49ce4dd378c6f805c5b379f5/detekt-api/src/main/kotlin/dev/detekt/api/internal/Validation.kt",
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
        index: 5435usize,
        id: "e1d51091c3a3ccf1",
        pattern: "[-\\\\'A-Z\\.a-z ]+( \\([-A-Za-z 0-9]+\\))?",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/langtools/tools/propertiesparser/parser/MessageLine.java",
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
        index: 6128usize,
        id: "28c4429ba27ba1a2",
        pattern: "[a-fA-F0-9]{8}(-[a-fA-F0-9]{4}){3}-[a-fA-F0-9]{12}",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/spellchecker/src/com/intellij/spellchecker/inspections/PlainTextSplitter.java",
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
        index: 5423usize,
        id: "97dd77572471366b",
        pattern: "[-+]?(\\.[0-9]+|[0-9]+(\\.[0-9]*)?)([eE][-+]?[0-9]+)?",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/yaml/backend/src/schema/YamlGenericValueAdapter.java",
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
        index: 5406usize,
        id: "52d79b102f69a2e3",
        pattern: "[+-]?(?:(?:[0-9]+(?:\\.[0-9]*)?)|\\.[0-9]+)",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/theme/KeycloakSanitizerPolicy.java",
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
        index: 3347usize,
        id: "f9c3d709fe65d872",
        pattern: "-?(0|[1-9][0-9]*)(\\.[0-9]+)?([eE][+-]?[0-9]+)?",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/json/src/com/intellij/json/codeinsight/StandardJsonLiteralChecker.java",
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
        index: 3348usize,
        id: "f9edcf4217b2bc53",
        pattern: "-?(?:0|[1-9][0-9]*)(?:\\.[0-9]+)?(?:[eE][-+]?[0-9]+)?",
        engine: "Java Pattern",
        url: "https://github.com/google/gson/blob/dae37cf0fe12235b76fb09f01118a0a8c8823f42/gson/src/main/java/com/google/gson/stream/JsonWriter.java",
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
        index: 297usize,
        id: "befdca30d0deb68a",
        pattern: "# flags: ([a-z\\-]+(, ([a-z\\-]+))*)",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/langtools/tools/propertiesparser/parser/MessageLine.java",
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
        index: 3582usize,
        id: "8f8bb91e596c68c8",
        pattern: "/(he(lp?)?|\\?) ",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.jshell/share/classes/jdk/internal/jshell/tool/JShellTool.java",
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
        index: 3365usize,
        id: "3999c75641920d51",
        pattern: "-Xms[0-9]+[kKmMgGtT]?+",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-tools/hadoop-rumen/src/main/java/org/apache/hadoop/tools/rumen/datatypes/util/MapReduceJobPropertiesParser.java",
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
        index: 3368usize,
        id: "d906bf03984b484c",
        pattern: "-Xmx[0-9]+[kKmMgGtT]?+",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-tools/hadoop-rumen/src/main/java/org/apache/hadoop/tools/rumen/datatypes/util/MapReduceJobPropertiesParser.java",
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
        index: 842usize,
        id: "7742300615f86ab5",
        pattern: "(?:#(?:[0-9a-fA-F]{3}(?:[0-9a-fA-F]{3})?))",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/theme/KeycloakSanitizerPolicy.java",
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
    support::Entry {
        local: 20usize,
        index: 961usize,
        id: "5de61593309843ec",
        pattern: "(?:\\+([0-9a-zA-Z-]+(?:\\.[0-9a-zA-Z-]+)*))?",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/mapper-version/src/main/java/org/elasticsearch/xpack/versionfield/VersionEncoder.java",
        dialect: "java",
        native: Some(native_count_20),
        rust: Some(rust_count_20),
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
        local: 21usize,
        index: 8127usize,
        id: "386cb6778f7d0237",
        pattern: "\\r?+\\n|\\r",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/blocks/EmptyCatchBlockCheck.java",
        dialect: "java",
        native: Some(native_count_21),
        rust: Some(rust_count_21),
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
    fn setup_native_d097a54be7100c6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D097A54BE7100C6D,
        GROUP_NAME,
        "count_java_0_9a_fa_f_d097a54be7100c6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d097a54be7100c6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d097a54be7100c6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d097a54be7100c6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d097a54be7100c6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d097a54be7100c6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d097a54be7100c6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d097a54be7100c6d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d097a54be7100c6d)]
    #[bench::space_run(args = (8usize), setup = setup_native_d097a54be7100c6d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d097a54be7100c6d)]
    #[bench::alternating(args = (10usize), setup = setup_native_d097a54be7100c6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d097a54be7100c6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d097a54be7100c6d)]
    fn native_d097a54be7100c6d(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d097a54be7100c6d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d097a54be7100c6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D097A54BE7100C6D,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_d097a54be7100c6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d097a54be7100c6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d097a54be7100c6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d097a54be7100c6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d097a54be7100c6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d097a54be7100c6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d097a54be7100c6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d097a54be7100c6d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d097a54be7100c6d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d097a54be7100c6d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d097a54be7100c6d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d097a54be7100c6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d097a54be7100c6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d097a54be7100c6d)]
    fn rust_d097a54be7100c6d(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d097a54be7100c6d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d097a54be7100c6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D097A54BE7100C6D,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_d097a54be7100c6d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d097a54be7100c6d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d097a54be7100c6d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d097a54be7100c6d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d097a54be7100c6d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d097a54be7100c6d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d097a54be7100c6d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d097a54be7100c6d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d097a54be7100c6d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d097a54be7100c6d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d097a54be7100c6d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d097a54be7100c6d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d097a54be7100c6d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d097a54be7100c6d)]
    fn reference_d097a54be7100c6d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d097a54be7100c6d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78516ab979b56a7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_78516AB979B56A7E,
        GROUP_NAME,
        "count_rust_a_z_0_9_78516ab979b56a7e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_78516ab979b56a7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78516ab979b56a7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78516ab979b56a7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78516ab979b56a7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78516ab979b56a7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78516ab979b56a7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78516ab979b56a7e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78516ab979b56a7e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78516ab979b56a7e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78516ab979b56a7e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78516ab979b56a7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78516ab979b56a7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78516ab979b56a7e)]
    fn rust_78516ab979b56a7e(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78516ab979b56a7e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78516ab979b56a7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78516AB979B56A7E,
        GROUP_NAME,
        "count_rust_a_z_0_9_78516ab979b56a7e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78516ab979b56a7e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78516ab979b56a7e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78516ab979b56a7e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78516ab979b56a7e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78516ab979b56a7e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78516ab979b56a7e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78516ab979b56a7e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78516ab979b56a7e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78516ab979b56a7e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78516ab979b56a7e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78516ab979b56a7e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78516ab979b56a7e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78516ab979b56a7e)]
    fn reference_78516ab979b56a7e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78516ab979b56a7e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7813a69a5f573d9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7813A69A5F573D9E,
        GROUP_NAME,
        "count_rust_p_0_9_d_7813a69a5f573d9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7813a69a5f573d9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7813a69a5f573d9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7813a69a5f573d9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7813a69a5f573d9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7813a69a5f573d9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7813a69a5f573d9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7813a69a5f573d9e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7813a69a5f573d9e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7813a69a5f573d9e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7813a69a5f573d9e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7813a69a5f573d9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7813a69a5f573d9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7813a69a5f573d9e)]
    fn rust_7813a69a5f573d9e(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7813a69a5f573d9e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7813a69a5f573d9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7813A69A5F573D9E,
        GROUP_NAME,
        "count_rust_p_0_9_d_7813a69a5f573d9e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7813a69a5f573d9e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7813a69a5f573d9e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7813a69a5f573d9e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7813a69a5f573d9e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7813a69a5f573d9e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7813a69a5f573d9e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7813a69a5f573d9e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7813a69a5f573d9e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7813a69a5f573d9e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7813a69a5f573d9e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7813a69a5f573d9e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7813a69a5f573d9e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7813a69a5f573d9e)]
    fn reference_7813a69a5f573d9e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7813a69a5f573d9e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b504f009dcd40f9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B504F009DCD40F9C,
        GROUP_NAME,
        "count_rust_p_0_9_y_b504f009dcd40f9c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b504f009dcd40f9c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b504f009dcd40f9c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b504f009dcd40f9c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b504f009dcd40f9c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b504f009dcd40f9c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b504f009dcd40f9c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b504f009dcd40f9c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b504f009dcd40f9c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b504f009dcd40f9c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b504f009dcd40f9c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b504f009dcd40f9c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b504f009dcd40f9c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b504f009dcd40f9c)]
    fn rust_b504f009dcd40f9c(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b504f009dcd40f9c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b504f009dcd40f9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B504F009DCD40F9C,
        GROUP_NAME,
        "count_rust_p_0_9_y_b504f009dcd40f9c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b504f009dcd40f9c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b504f009dcd40f9c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b504f009dcd40f9c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b504f009dcd40f9c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b504f009dcd40f9c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b504f009dcd40f9c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b504f009dcd40f9c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b504f009dcd40f9c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b504f009dcd40f9c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b504f009dcd40f9c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b504f009dcd40f9c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b504f009dcd40f9c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b504f009dcd40f9c)]
    fn reference_b504f009dcd40f9c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b504f009dcd40f9c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3e54950bd08ade65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3E54950BD08ADE65,
        GROUP_NAME,
        "count_rust_a_za_z0_9_3e54950bd08ade65"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3e54950bd08ade65)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3e54950bd08ade65)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3e54950bd08ade65)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3e54950bd08ade65)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3e54950bd08ade65)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3e54950bd08ade65)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3e54950bd08ade65)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3e54950bd08ade65)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3e54950bd08ade65)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3e54950bd08ade65)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3e54950bd08ade65)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3e54950bd08ade65)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3e54950bd08ade65)]
    fn rust_3e54950bd08ade65(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3e54950bd08ade65"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e54950bd08ade65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E54950BD08ADE65,
        GROUP_NAME,
        "count_rust_a_za_z0_9_3e54950bd08ade65"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e54950bd08ade65)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e54950bd08ade65)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e54950bd08ade65)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e54950bd08ade65)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e54950bd08ade65)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e54950bd08ade65)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e54950bd08ade65)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e54950bd08ade65)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e54950bd08ade65)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e54950bd08ade65)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e54950bd08ade65)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e54950bd08ade65)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e54950bd08ade65)]
    fn reference_3e54950bd08ade65(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e54950bd08ade65"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_84e71f0217827dec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_84E71F0217827DEC,
        GROUP_NAME,
        "count_rust_a_za_z0_9_84e71f0217827dec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_84e71f0217827dec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_84e71f0217827dec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_84e71f0217827dec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_84e71f0217827dec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_84e71f0217827dec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_84e71f0217827dec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_84e71f0217827dec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_84e71f0217827dec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_84e71f0217827dec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_84e71f0217827dec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_84e71f0217827dec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_84e71f0217827dec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_84e71f0217827dec)]
    fn rust_84e71f0217827dec(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_84e71f0217827dec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_84e71f0217827dec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_84E71F0217827DEC,
        GROUP_NAME,
        "count_rust_a_za_z0_9_84e71f0217827dec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_84e71f0217827dec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_84e71f0217827dec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_84e71f0217827dec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_84e71f0217827dec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_84e71f0217827dec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_84e71f0217827dec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_84e71f0217827dec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_84e71f0217827dec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_84e71f0217827dec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_84e71f0217827dec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_84e71f0217827dec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_84e71f0217827dec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_84e71f0217827dec)]
    fn reference_84e71f0217827dec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_84e71f0217827dec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9129b229f33ab50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9129B229F33AB50,
        GROUP_NAME,
        "count_rust_a_z0_9_a_e9129b229f33ab50"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9129b229f33ab50)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9129b229f33ab50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9129b229f33ab50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9129b229f33ab50)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9129b229f33ab50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9129b229f33ab50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9129b229f33ab50)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9129b229f33ab50)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9129b229f33ab50)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9129b229f33ab50)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9129b229f33ab50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9129b229f33ab50)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9129b229f33ab50)]
    fn rust_e9129b229f33ab50(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9129b229f33ab50"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9129b229f33ab50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9129B229F33AB50,
        GROUP_NAME,
        "count_rust_a_z0_9_a_e9129b229f33ab50"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9129b229f33ab50)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9129b229f33ab50)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9129b229f33ab50)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9129b229f33ab50)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9129b229f33ab50)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9129b229f33ab50)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9129b229f33ab50)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9129b229f33ab50)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9129b229f33ab50)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9129b229f33ab50)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9129b229f33ab50)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9129b229f33ab50)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9129b229f33ab50)]
    fn reference_e9129b229f33ab50(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9129b229f33ab50"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e175b50d5bca8529(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E175B50D5BCA8529,
        GROUP_NAME,
        "count_rust_a_z0_9_a_e175b50d5bca8529"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e175b50d5bca8529)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e175b50d5bca8529)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e175b50d5bca8529)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e175b50d5bca8529)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e175b50d5bca8529)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e175b50d5bca8529)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e175b50d5bca8529)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e175b50d5bca8529)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e175b50d5bca8529)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e175b50d5bca8529)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e175b50d5bca8529)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e175b50d5bca8529)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e175b50d5bca8529)]
    fn rust_e175b50d5bca8529(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e175b50d5bca8529"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e175b50d5bca8529(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E175B50D5BCA8529,
        GROUP_NAME,
        "count_rust_a_z0_9_a_e175b50d5bca8529"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e175b50d5bca8529)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e175b50d5bca8529)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e175b50d5bca8529)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e175b50d5bca8529)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e175b50d5bca8529)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e175b50d5bca8529)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e175b50d5bca8529)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e175b50d5bca8529)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e175b50d5bca8529)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e175b50d5bca8529)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e175b50d5bca8529)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e175b50d5bca8529)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e175b50d5bca8529)]
    fn reference_e175b50d5bca8529(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e175b50d5bca8529"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef003a0eea66f23b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF003A0EEA66F23B,
        GROUP_NAME,
        "count_rust_aa_zz_aa_zz0_ef003a0eea66f23b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef003a0eea66f23b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef003a0eea66f23b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef003a0eea66f23b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef003a0eea66f23b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef003a0eea66f23b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef003a0eea66f23b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef003a0eea66f23b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef003a0eea66f23b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef003a0eea66f23b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef003a0eea66f23b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef003a0eea66f23b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef003a0eea66f23b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef003a0eea66f23b)]
    fn rust_ef003a0eea66f23b(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef003a0eea66f23b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef003a0eea66f23b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF003A0EEA66F23B,
        GROUP_NAME,
        "count_rust_aa_zz_aa_zz0_ef003a0eea66f23b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef003a0eea66f23b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef003a0eea66f23b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef003a0eea66f23b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef003a0eea66f23b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef003a0eea66f23b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef003a0eea66f23b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef003a0eea66f23b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef003a0eea66f23b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef003a0eea66f23b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef003a0eea66f23b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef003a0eea66f23b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef003a0eea66f23b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef003a0eea66f23b)]
    fn reference_ef003a0eea66f23b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef003a0eea66f23b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1d51091c3a3ccf1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E1D51091C3A3CCF1,
        GROUP_NAME,
        "count_rust_a_z_a_z_e1d51091c3a3ccf1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e1d51091c3a3ccf1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1d51091c3a3ccf1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1d51091c3a3ccf1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1d51091c3a3ccf1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1d51091c3a3ccf1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1d51091c3a3ccf1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1d51091c3a3ccf1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1d51091c3a3ccf1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1d51091c3a3ccf1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1d51091c3a3ccf1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1d51091c3a3ccf1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1d51091c3a3ccf1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1d51091c3a3ccf1)]
    fn rust_e1d51091c3a3ccf1(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1d51091c3a3ccf1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1d51091c3a3ccf1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1D51091C3A3CCF1,
        GROUP_NAME,
        "count_rust_a_z_a_z_e1d51091c3a3ccf1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1d51091c3a3ccf1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1d51091c3a3ccf1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1d51091c3a3ccf1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1d51091c3a3ccf1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1d51091c3a3ccf1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1d51091c3a3ccf1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1d51091c3a3ccf1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1d51091c3a3ccf1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1d51091c3a3ccf1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1d51091c3a3ccf1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1d51091c3a3ccf1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1d51091c3a3ccf1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1d51091c3a3ccf1)]
    fn reference_e1d51091c3a3ccf1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1d51091c3a3ccf1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28c4429ba27ba1a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28C4429BA27BA1A2,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_28c4429ba27ba1a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28c4429ba27ba1a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28c4429ba27ba1a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28c4429ba27ba1a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28c4429ba27ba1a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28c4429ba27ba1a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28c4429ba27ba1a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28c4429ba27ba1a2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28c4429ba27ba1a2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28c4429ba27ba1a2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28c4429ba27ba1a2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28c4429ba27ba1a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28c4429ba27ba1a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28c4429ba27ba1a2)]
    fn rust_28c4429ba27ba1a2(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28c4429ba27ba1a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28c4429ba27ba1a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28C4429BA27BA1A2,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_28c4429ba27ba1a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28c4429ba27ba1a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28c4429ba27ba1a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28c4429ba27ba1a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28c4429ba27ba1a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28c4429ba27ba1a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28c4429ba27ba1a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28c4429ba27ba1a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28c4429ba27ba1a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28c4429ba27ba1a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28c4429ba27ba1a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28c4429ba27ba1a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28c4429ba27ba1a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28c4429ba27ba1a2)]
    fn reference_28c4429ba27ba1a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28c4429ba27ba1a2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_97dd77572471366b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_97DD77572471366B,
        GROUP_NAME,
        "count_rust_0_9_0_9_97dd77572471366b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_97dd77572471366b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_97dd77572471366b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_97dd77572471366b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_97dd77572471366b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_97dd77572471366b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_97dd77572471366b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_97dd77572471366b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_97dd77572471366b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_97dd77572471366b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_97dd77572471366b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_97dd77572471366b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_97dd77572471366b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_97dd77572471366b)]
    fn rust_97dd77572471366b(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_97dd77572471366b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_97dd77572471366b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_97DD77572471366B,
        GROUP_NAME,
        "count_rust_0_9_0_9_97dd77572471366b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_97dd77572471366b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_97dd77572471366b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_97dd77572471366b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_97dd77572471366b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_97dd77572471366b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_97dd77572471366b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_97dd77572471366b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_97dd77572471366b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_97dd77572471366b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_97dd77572471366b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_97dd77572471366b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_97dd77572471366b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_97dd77572471366b)]
    fn reference_97dd77572471366b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_97dd77572471366b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52d79b102f69a2e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_52D79B102F69A2E3,
        GROUP_NAME,
        "count_rust_0_9_0_9_52d79b102f69a2e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_52d79b102f69a2e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52d79b102f69a2e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52d79b102f69a2e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52d79b102f69a2e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52d79b102f69a2e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52d79b102f69a2e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52d79b102f69a2e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52d79b102f69a2e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52d79b102f69a2e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52d79b102f69a2e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52d79b102f69a2e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52d79b102f69a2e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52d79b102f69a2e3)]
    fn rust_52d79b102f69a2e3(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52d79b102f69a2e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52d79b102f69a2e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52D79B102F69A2E3,
        GROUP_NAME,
        "count_rust_0_9_0_9_52d79b102f69a2e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52d79b102f69a2e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52d79b102f69a2e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52d79b102f69a2e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52d79b102f69a2e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52d79b102f69a2e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52d79b102f69a2e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52d79b102f69a2e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52d79b102f69a2e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52d79b102f69a2e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52d79b102f69a2e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52d79b102f69a2e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52d79b102f69a2e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52d79b102f69a2e3)]
    fn reference_52d79b102f69a2e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52d79b102f69a2e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f9c3d709fe65d872(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F9C3D709FE65D872,
        GROUP_NAME,
        "count_rust_0_1_9_0_f9c3d709fe65d872"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f9c3d709fe65d872)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9c3d709fe65d872)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9c3d709fe65d872)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9c3d709fe65d872)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9c3d709fe65d872)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9c3d709fe65d872)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9c3d709fe65d872)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9c3d709fe65d872)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9c3d709fe65d872)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9c3d709fe65d872)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9c3d709fe65d872)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9c3d709fe65d872)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9c3d709fe65d872)]
    fn rust_f9c3d709fe65d872(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9c3d709fe65d872"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9c3d709fe65d872(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9C3D709FE65D872,
        GROUP_NAME,
        "count_rust_0_1_9_0_f9c3d709fe65d872"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9c3d709fe65d872)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9c3d709fe65d872)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9c3d709fe65d872)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9c3d709fe65d872)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9c3d709fe65d872)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9c3d709fe65d872)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9c3d709fe65d872)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9c3d709fe65d872)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9c3d709fe65d872)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9c3d709fe65d872)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9c3d709fe65d872)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9c3d709fe65d872)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9c3d709fe65d872)]
    fn reference_f9c3d709fe65d872(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9c3d709fe65d872"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f9edcf4217b2bc53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F9EDCF4217B2BC53,
        GROUP_NAME,
        "count_rust_0_1_9_0_f9edcf4217b2bc53"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f9edcf4217b2bc53)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f9edcf4217b2bc53)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f9edcf4217b2bc53)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f9edcf4217b2bc53)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f9edcf4217b2bc53)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f9edcf4217b2bc53)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f9edcf4217b2bc53)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f9edcf4217b2bc53)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f9edcf4217b2bc53)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f9edcf4217b2bc53)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f9edcf4217b2bc53)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f9edcf4217b2bc53)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f9edcf4217b2bc53)]
    fn rust_f9edcf4217b2bc53(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f9edcf4217b2bc53"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f9edcf4217b2bc53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F9EDCF4217B2BC53,
        GROUP_NAME,
        "count_rust_0_1_9_0_f9edcf4217b2bc53"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f9edcf4217b2bc53)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f9edcf4217b2bc53)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f9edcf4217b2bc53)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f9edcf4217b2bc53)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f9edcf4217b2bc53)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f9edcf4217b2bc53)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f9edcf4217b2bc53)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f9edcf4217b2bc53)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f9edcf4217b2bc53)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f9edcf4217b2bc53)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f9edcf4217b2bc53)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f9edcf4217b2bc53)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f9edcf4217b2bc53)]
    fn reference_f9edcf4217b2bc53(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f9edcf4217b2bc53"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_befdca30d0deb68a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BEFDCA30D0DEB68A,
        GROUP_NAME,
        "count_rust_flags_a_z_a_befdca30d0deb68a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_befdca30d0deb68a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_befdca30d0deb68a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_befdca30d0deb68a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_befdca30d0deb68a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_befdca30d0deb68a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_befdca30d0deb68a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_befdca30d0deb68a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_befdca30d0deb68a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_befdca30d0deb68a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_befdca30d0deb68a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_befdca30d0deb68a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_befdca30d0deb68a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_befdca30d0deb68a)]
    fn rust_befdca30d0deb68a(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_befdca30d0deb68a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_befdca30d0deb68a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BEFDCA30D0DEB68A,
        GROUP_NAME,
        "count_rust_flags_a_z_a_befdca30d0deb68a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_befdca30d0deb68a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_befdca30d0deb68a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_befdca30d0deb68a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_befdca30d0deb68a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_befdca30d0deb68a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_befdca30d0deb68a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_befdca30d0deb68a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_befdca30d0deb68a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_befdca30d0deb68a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_befdca30d0deb68a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_befdca30d0deb68a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_befdca30d0deb68a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_befdca30d0deb68a)]
    fn reference_befdca30d0deb68a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_befdca30d0deb68a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8f8bb91e596c68c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8F8BB91E596C68C8, GROUP_NAME, "count_rust_he_lp_8f8bb91e596c68c8")]
    #[bench::empty(args = (0usize), setup = setup_rust_8f8bb91e596c68c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8f8bb91e596c68c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8f8bb91e596c68c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8f8bb91e596c68c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8f8bb91e596c68c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8f8bb91e596c68c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8f8bb91e596c68c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8f8bb91e596c68c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8f8bb91e596c68c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8f8bb91e596c68c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8f8bb91e596c68c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8f8bb91e596c68c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8f8bb91e596c68c8)]
    fn rust_8f8bb91e596c68c8(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8f8bb91e596c68c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f8bb91e596c68c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F8BB91E596C68C8,
        GROUP_NAME,
        "count_rust_he_lp_8f8bb91e596c68c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f8bb91e596c68c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f8bb91e596c68c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f8bb91e596c68c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f8bb91e596c68c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f8bb91e596c68c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f8bb91e596c68c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f8bb91e596c68c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f8bb91e596c68c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f8bb91e596c68c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f8bb91e596c68c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f8bb91e596c68c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f8bb91e596c68c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f8bb91e596c68c8)]
    fn reference_8f8bb91e596c68c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f8bb91e596c68c8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3999c75641920d51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3999C75641920D51,
        GROUP_NAME,
        "count_java_xms_0_9_kkmmggtt_3999c75641920d51"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3999c75641920d51)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3999c75641920d51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3999c75641920d51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3999c75641920d51)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3999c75641920d51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3999c75641920d51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3999c75641920d51)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3999c75641920d51)]
    #[bench::space_run(args = (8usize), setup = setup_native_3999c75641920d51)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3999c75641920d51)]
    #[bench::alternating(args = (10usize), setup = setup_native_3999c75641920d51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3999c75641920d51)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3999c75641920d51)]
    fn native_3999c75641920d51(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3999c75641920d51"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3999c75641920d51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3999C75641920D51,
        GROUP_NAME,
        "count_rust_xms_0_9_kkmmggtt_3999c75641920d51"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3999c75641920d51)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3999c75641920d51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3999c75641920d51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3999c75641920d51)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3999c75641920d51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3999c75641920d51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3999c75641920d51)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3999c75641920d51)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3999c75641920d51)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3999c75641920d51)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3999c75641920d51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3999c75641920d51)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3999c75641920d51)]
    fn rust_3999c75641920d51(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3999c75641920d51"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3999c75641920d51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3999C75641920D51,
        GROUP_NAME,
        "count_rust_xms_0_9_kkmmggtt_3999c75641920d51"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3999c75641920d51)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3999c75641920d51)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3999c75641920d51)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3999c75641920d51)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3999c75641920d51)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3999c75641920d51)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3999c75641920d51)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3999c75641920d51)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3999c75641920d51)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3999c75641920d51)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3999c75641920d51)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3999c75641920d51)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3999c75641920d51)]
    fn reference_3999c75641920d51(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3999c75641920d51"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d906bf03984b484c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D906BF03984B484C,
        GROUP_NAME,
        "count_java_xmx_0_9_kkmmggtt_d906bf03984b484c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d906bf03984b484c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d906bf03984b484c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d906bf03984b484c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d906bf03984b484c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d906bf03984b484c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d906bf03984b484c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d906bf03984b484c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d906bf03984b484c)]
    #[bench::space_run(args = (8usize), setup = setup_native_d906bf03984b484c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d906bf03984b484c)]
    #[bench::alternating(args = (10usize), setup = setup_native_d906bf03984b484c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d906bf03984b484c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d906bf03984b484c)]
    fn native_d906bf03984b484c(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d906bf03984b484c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d906bf03984b484c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D906BF03984B484C,
        GROUP_NAME,
        "count_rust_xmx_0_9_kkmmggtt_d906bf03984b484c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d906bf03984b484c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d906bf03984b484c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d906bf03984b484c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d906bf03984b484c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d906bf03984b484c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d906bf03984b484c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d906bf03984b484c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d906bf03984b484c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d906bf03984b484c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d906bf03984b484c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d906bf03984b484c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d906bf03984b484c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d906bf03984b484c)]
    fn rust_d906bf03984b484c(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d906bf03984b484c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d906bf03984b484c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D906BF03984B484C,
        GROUP_NAME,
        "count_rust_xmx_0_9_kkmmggtt_d906bf03984b484c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d906bf03984b484c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d906bf03984b484c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d906bf03984b484c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d906bf03984b484c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d906bf03984b484c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d906bf03984b484c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d906bf03984b484c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d906bf03984b484c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d906bf03984b484c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d906bf03984b484c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d906bf03984b484c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d906bf03984b484c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d906bf03984b484c)]
    fn reference_d906bf03984b484c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d906bf03984b484c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7742300615f86ab5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7742300615F86AB5,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_7742300615f86ab5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7742300615f86ab5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7742300615f86ab5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7742300615f86ab5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7742300615f86ab5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7742300615f86ab5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7742300615f86ab5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7742300615f86ab5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7742300615f86ab5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7742300615f86ab5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7742300615f86ab5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7742300615f86ab5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7742300615f86ab5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7742300615f86ab5)]
    fn rust_7742300615f86ab5(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7742300615f86ab5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7742300615f86ab5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7742300615F86AB5,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_7742300615f86ab5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7742300615f86ab5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7742300615f86ab5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7742300615f86ab5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7742300615f86ab5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7742300615f86ab5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7742300615f86ab5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7742300615f86ab5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7742300615f86ab5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7742300615f86ab5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7742300615f86ab5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7742300615f86ab5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7742300615f86ab5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7742300615f86ab5)]
    fn reference_7742300615f86ab5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7742300615f86ab5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5de61593309843ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5DE61593309843EC,
        GROUP_NAME,
        "count_rust_0_9a_za_z_5de61593309843ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5de61593309843ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5de61593309843ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5de61593309843ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5de61593309843ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5de61593309843ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5de61593309843ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5de61593309843ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5de61593309843ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5de61593309843ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5de61593309843ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5de61593309843ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5de61593309843ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5de61593309843ec)]
    fn rust_5de61593309843ec(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5de61593309843ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5de61593309843ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5DE61593309843EC,
        GROUP_NAME,
        "count_rust_0_9a_za_z_5de61593309843ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5de61593309843ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5de61593309843ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5de61593309843ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5de61593309843ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5de61593309843ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5de61593309843ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5de61593309843ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5de61593309843ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5de61593309843ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5de61593309843ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5de61593309843ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5de61593309843ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5de61593309843ec)]
    fn reference_5de61593309843ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5de61593309843ec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_386cb6778f7d0237(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_386CB6778F7D0237,
        GROUP_NAME,
        "count_java_r_n_r_386cb6778f7d0237"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_386cb6778f7d0237)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_386cb6778f7d0237)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_386cb6778f7d0237)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_386cb6778f7d0237)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_386cb6778f7d0237)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_386cb6778f7d0237)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_386cb6778f7d0237)]
    #[bench::zero_run(args = (7usize), setup = setup_native_386cb6778f7d0237)]
    #[bench::space_run(args = (8usize), setup = setup_native_386cb6778f7d0237)]
    #[bench::newline_run(args = (9usize), setup = setup_native_386cb6778f7d0237)]
    #[bench::alternating(args = (10usize), setup = setup_native_386cb6778f7d0237)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_386cb6778f7d0237)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_386cb6778f7d0237)]
    fn native_386cb6778f7d0237(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_386cb6778f7d0237"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_386cb6778f7d0237(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_386CB6778F7D0237, GROUP_NAME, "count_rust_r_n_r_386cb6778f7d0237")]
    #[bench::empty(args = (0usize), setup = setup_rust_386cb6778f7d0237)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_386cb6778f7d0237)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_386cb6778f7d0237)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_386cb6778f7d0237)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_386cb6778f7d0237)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_386cb6778f7d0237)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_386cb6778f7d0237)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_386cb6778f7d0237)]
    #[bench::space_run(args = (8usize), setup = setup_rust_386cb6778f7d0237)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_386cb6778f7d0237)]
    #[bench::alternating(args = (10usize), setup = setup_rust_386cb6778f7d0237)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_386cb6778f7d0237)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_386cb6778f7d0237)]
    fn rust_386cb6778f7d0237(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_386cb6778f7d0237"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_386cb6778f7d0237(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_386CB6778F7D0237,
        GROUP_NAME,
        "count_rust_r_n_r_386cb6778f7d0237"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_386cb6778f7d0237)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_386cb6778f7d0237)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_386cb6778f7d0237)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_386cb6778f7d0237)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_386cb6778f7d0237)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_386cb6778f7d0237)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_386cb6778f7d0237)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_386cb6778f7d0237)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_386cb6778f7d0237)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_386cb6778f7d0237)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_386cb6778f7d0237)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_386cb6778f7d0237)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_386cb6778f7d0237)]
    fn reference_386cb6778f7d0237(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_386cb6778f7d0237"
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
                criterion::BenchmarkId::new(NATIVE_D097A54BE7100C6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d097a54be7100c6d(regime);
                    bencher.iter(|| native_d097a54be7100c6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D097A54BE7100C6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d097a54be7100c6d(regime);
                    bencher.iter(|| rust_d097a54be7100c6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D097A54BE7100C6D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d097a54be7100c6d(regime);
                    bencher.iter(|| reference_d097a54be7100c6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78516AB979B56A7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78516ab979b56a7e(regime);
                    bencher.iter(|| rust_78516ab979b56a7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78516AB979B56A7E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78516ab979b56a7e(regime);
                    bencher.iter(|| reference_78516ab979b56a7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7813A69A5F573D9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7813a69a5f573d9e(regime);
                    bencher.iter(|| rust_7813a69a5f573d9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7813A69A5F573D9E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7813a69a5f573d9e(regime);
                    bencher.iter(|| reference_7813a69a5f573d9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B504F009DCD40F9C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b504f009dcd40f9c(regime);
                    bencher.iter(|| rust_b504f009dcd40f9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B504F009DCD40F9C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b504f009dcd40f9c(regime);
                    bencher.iter(|| reference_b504f009dcd40f9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3E54950BD08ADE65.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3e54950bd08ade65(regime);
                    bencher.iter(|| rust_3e54950bd08ade65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E54950BD08ADE65.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e54950bd08ade65(regime);
                    bencher.iter(|| reference_3e54950bd08ade65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_84E71F0217827DEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_84e71f0217827dec(regime);
                    bencher.iter(|| rust_84e71f0217827dec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_84E71F0217827DEC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_84e71f0217827dec(regime);
                    bencher.iter(|| reference_84e71f0217827dec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9129B229F33AB50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9129b229f33ab50(regime);
                    bencher.iter(|| rust_e9129b229f33ab50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9129B229F33AB50.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9129b229f33ab50(regime);
                    bencher.iter(|| reference_e9129b229f33ab50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E175B50D5BCA8529.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e175b50d5bca8529(regime);
                    bencher.iter(|| rust_e175b50d5bca8529(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E175B50D5BCA8529.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e175b50d5bca8529(regime);
                    bencher.iter(|| reference_e175b50d5bca8529(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF003A0EEA66F23B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef003a0eea66f23b(regime);
                    bencher.iter(|| rust_ef003a0eea66f23b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF003A0EEA66F23B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef003a0eea66f23b(regime);
                    bencher.iter(|| reference_ef003a0eea66f23b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1D51091C3A3CCF1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1d51091c3a3ccf1(regime);
                    bencher.iter(|| rust_e1d51091c3a3ccf1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1D51091C3A3CCF1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1d51091c3a3ccf1(regime);
                    bencher.iter(|| reference_e1d51091c3a3ccf1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28C4429BA27BA1A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28c4429ba27ba1a2(regime);
                    bencher.iter(|| rust_28c4429ba27ba1a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28C4429BA27BA1A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28c4429ba27ba1a2(regime);
                    bencher.iter(|| reference_28c4429ba27ba1a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_97DD77572471366B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_97dd77572471366b(regime);
                    bencher.iter(|| rust_97dd77572471366b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_97DD77572471366B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_97dd77572471366b(regime);
                    bencher.iter(|| reference_97dd77572471366b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52D79B102F69A2E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52d79b102f69a2e3(regime);
                    bencher.iter(|| rust_52d79b102f69a2e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52D79B102F69A2E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52d79b102f69a2e3(regime);
                    bencher.iter(|| reference_52d79b102f69a2e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F9C3D709FE65D872.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9c3d709fe65d872(regime);
                    bencher.iter(|| rust_f9c3d709fe65d872(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9C3D709FE65D872.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9c3d709fe65d872(regime);
                    bencher.iter(|| reference_f9c3d709fe65d872(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F9EDCF4217B2BC53.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f9edcf4217b2bc53(regime);
                    bencher.iter(|| rust_f9edcf4217b2bc53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F9EDCF4217B2BC53.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f9edcf4217b2bc53(regime);
                    bencher.iter(|| reference_f9edcf4217b2bc53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BEFDCA30D0DEB68A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_befdca30d0deb68a(regime);
                    bencher.iter(|| rust_befdca30d0deb68a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BEFDCA30D0DEB68A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_befdca30d0deb68a(regime);
                    bencher.iter(|| reference_befdca30d0deb68a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8F8BB91E596C68C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8f8bb91e596c68c8(regime);
                    bencher.iter(|| rust_8f8bb91e596c68c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F8BB91E596C68C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f8bb91e596c68c8(regime);
                    bencher.iter(|| reference_8f8bb91e596c68c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3999C75641920D51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3999c75641920d51(regime);
                    bencher.iter(|| native_3999c75641920d51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3999C75641920D51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3999c75641920d51(regime);
                    bencher.iter(|| rust_3999c75641920d51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3999C75641920D51.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3999c75641920d51(regime);
                    bencher.iter(|| reference_3999c75641920d51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D906BF03984B484C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d906bf03984b484c(regime);
                    bencher.iter(|| native_d906bf03984b484c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D906BF03984B484C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d906bf03984b484c(regime);
                    bencher.iter(|| rust_d906bf03984b484c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D906BF03984B484C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d906bf03984b484c(regime);
                    bencher.iter(|| reference_d906bf03984b484c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7742300615F86AB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7742300615f86ab5(regime);
                    bencher.iter(|| rust_7742300615f86ab5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7742300615F86AB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7742300615f86ab5(regime);
                    bencher.iter(|| reference_7742300615f86ab5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5DE61593309843EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5de61593309843ec(regime);
                    bencher.iter(|| rust_5de61593309843ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5DE61593309843EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5de61593309843ec(regime);
                    bencher.iter(|| reference_5de61593309843ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_386CB6778F7D0237.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_386cb6778f7d0237(regime);
                    bencher.iter(|| native_386cb6778f7d0237(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_386CB6778F7D0237.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_386cb6778f7d0237(regime);
                    bencher.iter(|| rust_386cb6778f7d0237(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_386CB6778F7D0237.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_386cb6778f7d0237(regime);
                    bencher.iter(|| reference_386cb6778f7d0237(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_D097A54BE7100C6D , RUST_D097A54BE7100C6D , REFERENCE_D097A54BE7100C6D , RUST_78516AB979B56A7E , REFERENCE_78516AB979B56A7E , RUST_7813A69A5F573D9E , REFERENCE_7813A69A5F573D9E , RUST_B504F009DCD40F9C , REFERENCE_B504F009DCD40F9C , RUST_3E54950BD08ADE65 , REFERENCE_3E54950BD08ADE65 , RUST_84E71F0217827DEC , REFERENCE_84E71F0217827DEC , RUST_E9129B229F33AB50 , REFERENCE_E9129B229F33AB50 , RUST_E175B50D5BCA8529 , REFERENCE_E175B50D5BCA8529 , RUST_EF003A0EEA66F23B , REFERENCE_EF003A0EEA66F23B , RUST_E1D51091C3A3CCF1 , REFERENCE_E1D51091C3A3CCF1 , RUST_28C4429BA27BA1A2 , REFERENCE_28C4429BA27BA1A2 , RUST_97DD77572471366B , REFERENCE_97DD77572471366B , RUST_52D79B102F69A2E3 , REFERENCE_52D79B102F69A2E3 , RUST_F9C3D709FE65D872 , REFERENCE_F9C3D709FE65D872 , RUST_F9EDCF4217B2BC53 , REFERENCE_F9EDCF4217B2BC53 , RUST_BEFDCA30D0DEB68A , REFERENCE_BEFDCA30D0DEB68A , RUST_8F8BB91E596C68C8 , REFERENCE_8F8BB91E596C68C8 , NATIVE_3999C75641920D51 , RUST_3999C75641920D51 , REFERENCE_3999C75641920D51 , NATIVE_D906BF03984B484C , RUST_D906BF03984B484C , REFERENCE_D906BF03984B484C , RUST_7742300615F86AB5 , REFERENCE_7742300615F86AB5 , RUST_5DE61593309843EC , REFERENCE_5DE61593309843EC , NATIVE_386CB6778F7D0237 , RUST_386CB6778F7D0237 , REFERENCE_386CB6778F7D0237] , } , } ,);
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
