//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_foreign_syntax_000";
regexity::regex!(
    Native0,
    "&\\p{Alnum}{2};?|#\\p{Alnum}{3,6}|0x\\p{Alnum}?",
    dialect = Java
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "((^')|[^\\p{Alnum}]')$", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "(?:javascript:)?\\Qhistory.go(-1)\\E",
    dialect = Java
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "([\\p{Alnum}$_.]+)=(.*)", dialect = Java);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "(\\$\\$Lambda)/(0x)?\\p{XDigit}+$", dialect = Java);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "(\\$Lambda\\$)\\d+/(0x)?\\p{XDigit}+$",
    dialect = Java
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "(\\p{Print}+) \\-\\> (\\p{Print}+)$",
    dialect = Java
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "(\\p{XDigit}+)(?:\\.{2}(\\p{XDigit}+))?\\s*;\\s+(\\w+)[;\\s].*",
    dialect = Java
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "(\\p{XDigit}+)(?:\\.{2}(\\p{XDigit}+))?\\s+;\\s+(\\w+)\\s+#.*",
    dialect = Java
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native10,
    "(^|[^\\\\])\\(\\?<(\\p{Alpha}\\p{Alnum}*)>(.*?[^\\\\])?\\)",
    dialect = Java
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    ".*/(?<keyspace>\\w+)/(?<tableName>\\w+)-(?<tableId>[0-9a-f]{32})/(backups/|snapshots/(?<tag>[^/]+)/)?(\\.(?<indexName>[\\w-]+)/)?(?<component>[\\w-\\+]+)\\.(?<ext>[\\w]+)$",
    dialect = Java
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "[\\p{javaDigit}&&[^0-9]]", dialect = Java);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "[\\p{Alnum}-\\.]+", dialect = Java);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "[\\p{Blank}\\p{Punct}]+", dialect = Java);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "[\\p{javaLowerCase}\\p{javaUpperCase}0-9.$/_]*",
    dialect = Java
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "[\\p{Alpha}][\\p{Alnum}_]*", dialect = Java);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "[\\u0000-\\u001F\\u007F-\\u009F\\p{javaWhitespace}]",
    dialect = Java
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "[\\v\\h]", dialect = Java);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "[\\w-%\\. \t]*", dialect = Java);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "[^\\p{L}|\\p{M}|\\s]|\\||\\p{InSpacing_Modifier_Letters}",
    dialect = Java
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "\\G(\\d+)(y|Y|mo|MO|mO|Mo|w|W|d|D|h|H|s|S|ms|MS|mS|Ms|us|US|uS|Us|µs|µS|ns|NS|nS|Ns|m|M)",
    dialect = Java
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "\\G\\s*([ugoa]*)([+=-]+)([rwx]*)([,\\s]*)\\s*",
    dialect = Java
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "\\G\\s*([ugoa]*)([+=-]+)([rwxt]*)([,\\s]*)\\s*",
    dialect = Java
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "\\G\\s*([ugoa]*)([+=-]+)([rwxXt]+)([,\\s]*)\\s*",
    dialect = Java
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, "\\Q*\\E+", dialect = Java);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "\\p{javaWhitespace}*(default)\\p{javaWhitespace}+",
    dialect = Java
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "\\p{InCombiningDiacriticalMarks}+",
    dialect = Java
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Native28, "\\p{Alnum}+", dialect = Java);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Native29, "\\p{javaWhitespace}+", dialect = Java);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "^'($|[^\\p{Alnum}])", dialect = Java);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Native31,
    "^(((\\p{Alnum}([\\p{Alnum}-]*\\p{Alnum})?\\.)*\\p{Alnum}([\\p{Alnum}-]*\\p{Alnum})?)/)?\\p{Alpha}([\\w.-]*)$",
    dialect = Java
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 448usize,
        id: "e11e8e4caa8df6f7",
        pattern: "&\\p{Alnum}{2};?|#\\p{Alnum}{3,6}|0x\\p{Alnum}?",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/spellchecker/src/com/intellij/spellchecker/inspections/WordSplitter.java",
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
            "regex parse error:\n    &\\p{Alnum}{2};?|#\\p{Alnum}{3,6}|0x\\p{Alnum}?\n     ^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 600usize,
        id: "4e63c5720a3c275c",
        pattern: "((^')|[^\\p{Alnum}]')$",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/main/java/edu/umd/cs/findbugs/detect/FindSqlInjection.java",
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
            "regex parse error:\n    ((^')|[^\\p{Alnum}]')$\n            ^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 1103usize,
        id: "2e8dadc2a304ddb8",
        pattern: "(?:javascript:)?\\Qhistory.go(-1)\\E",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/theme/KeycloakSanitizerPolicy.java",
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
            "regex parse error:\n    (?:javascript:)?\\Qhistory.go(-1)\\E\n                    ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 2420usize,
        id: "8e9909ba024735e9",
        pattern: "([\\p{Alnum}$_.]+)=(.*)",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.compiler/share/classes/com/sun/tools/javac/main/Option.java",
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
            "regex parse error:\n    ([\\p{Alnum}$_.]+)=(.*)\n      ^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 2580usize,
        id: "3a296888928542c8",
        pattern: "(\\$\\$Lambda)/(0x)?\\p{XDigit}+$",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-runtime/src/main/java/org/apache/flink/runtime/webmonitor/threadinfo/VertexFlameGraphFactory.java",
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
            "regex parse error:\n    (\\$\\$Lambda)/(0x)?\\p{XDigit}+$\n                      ^^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 2579usize,
        id: "49bd18ce0d4c7117",
        pattern: "(\\$Lambda\\$)\\d+/(0x)?\\p{XDigit}+$",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-runtime/src/main/java/org/apache/flink/runtime/webmonitor/threadinfo/VertexFlameGraphFactory.java",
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
            "regex parse error:\n    (\\$Lambda\\$)\\d+/(0x)?\\p{XDigit}+$\n                         ^^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 2806usize,
        id: "07caa32030912a96",
        pattern: "(\\p{Print}+) \\-\\> (\\p{Print}+)$",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.base/share/classes/sun/net/ftp/impl/FtpClient.java",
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
            "regex parse error:\n    (\\p{Print}+) \\-\\> (\\p{Print}+)$\n     ^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 2808usize,
        id: "cce37fa43033bac5",
        pattern: "(\\p{XDigit}+)(?:\\.{2}(\\p{XDigit}+))?\\s*;\\s+(\\w+)[;\\s].*",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/jdk/src/classes/build/tools/generatecharacter/PropList.java",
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
            "regex parse error:\n    (\\p{XDigit}+)(?:\\.{2}(\\p{XDigit}+))?\\s*;\\s+(\\w+)[;\\s].*\n     ^^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 2809usize,
        id: "d6f0e84f1e8d110b",
        pattern: "(\\p{XDigit}+)(?:\\.{2}(\\p{XDigit}+))?\\s+;\\s+(\\w+)\\s+#.*",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/jdk/src/classes/build/tools/generatecharacter/CharacterScript.java",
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
            "regex parse error:\n    (\\p{XDigit}+)(?:\\.{2}(\\p{XDigit}+))?\\s+;\\s+(\\w+)\\s+#.*\n     ^^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 2804usize,
        id: "bb735457f632dffc",
        pattern: "(\\p{L1}|\\p{InLATIN_EXTENDED_A}|\\p{InLATIN_EXTENDED_B}|\\p{InLATIN_EXTENDED_C}|\\p{InLATIN_EXTENDED_D}|\\p{InLATIN_EXTENDED_E}).*",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/theme/DefaultThemeManager.java",
        dialect: "java",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some(
                "parse error at 76: \\p{InLATIN_EXTENDED_C} is not a recognized Unicode property",
            ),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (\\p{L1}|\\p{InLATIN_EXTENDED_A}|\\p{InLATIN_EXTENDED_B}|\\p{InLATIN_EXTENDED_C}|\\p{InLATIN_EXTENDED_D}|\\p{InLATIN_EXTENDED_E}).*\n     ^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 2948usize,
        id: "cc16bd79d1b8fea5",
        pattern: "(^|[^\\\\])\\(\\?<(\\p{Alpha}\\p{Alnum}*)>(.*?[^\\\\])?\\)",
        engine: "Kotlin Regex (Java Pattern)",
        url: "https://github.com/ktorio/ktor/blob/127a09a20267e49191405d2bc1e4abe3dd33d349/ktor-server/ktor-server-core/common/src/io/ktor/server/routing/RegexRouting.kt",
        dialect: "java",
        native: Some(native_count_10),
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
            "regex parse error:\n    (^|[^\\\\])\\(\\?<(\\p{Alpha}\\p{Alnum}*)>(.*?[^\\\\])?\\)\n                            ^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 3437usize,
        id: "b99bc3ac47acdfd1",
        pattern: ".*/(?<keyspace>\\w+)/(?<tableName>\\w+)-(?<tableId>[0-9a-f]{32})/(backups/|snapshots/(?<tag>[^/]+)/)?(\\.(?<indexName>[\\w-]+)/)?(?<component>[\\w-\\+]+)\\.(?<ext>[\\w]+)$",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/io/sstable/Descriptor.java",
        dialect: "java",
        native: Some(native_count_11),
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
            "regex parse error:\n    .*/(?<keyspace>\\w+)/(?<tableName>\\w+)-(?<tableId>[0-9a-f]{32})/(backups/|snapshots/(?<tag>[^/]+)/)?(\\.(?<indexName>[\\w-]+)/)?(?<component>[\\w-\\+]+)\\.(?<ext>[\\w]+)$\n                                                                                                                                               ^^\nerror: invalid range boundary, must be a literal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 5708usize,
        id: "22988102ff0e493a",
        pattern: "[\\p{javaDigit}&&[^0-9]]",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.base/share/classes/java/util/Scanner.java",
        dialect: "java",
        native: Some(native_count_12),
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
            "regex parse error:\n    [\\p{javaDigit}&&[^0-9]]\n     ^^^^^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 5692usize,
        id: "4352e9cd86df7916",
        pattern: "[\\p{Alnum}-\\.]+",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.jpackage/share/classes/jdk/jpackage/internal/cli/StandardValidator.java",
        dialect: "java",
        native: Some(native_count_13),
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
            "regex parse error:\n    [\\p{Alnum}-\\.]+\n     ^^^^^^^^^\nerror: invalid range boundary, must be a literal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 5695usize,
        id: "2975250d99158d8c",
        pattern: "[\\p{Blank}\\p{Punct}]+",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.base/unix/classes/sun/nio/fs/MimeTypesFileTypeDetector.java",
        dialect: "java",
        native: Some(native_count_14),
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
            "regex parse error:\n    [\\p{Blank}\\p{Punct}]+\n     ^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 5709usize,
        id: "473f5beec2817f34",
        pattern: "[\\p{javaLowerCase}\\p{javaUpperCase}0-9.$/_]*",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/gui/main/edu/umd/cs/findbugs/gui2/ViewFilter.java",
        dialect: "java",
        native: Some(native_count_15),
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
            "regex parse error:\n    [\\p{javaLowerCase}\\p{javaUpperCase}0-9.$/_]*\n     ^^^^^^^^^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 5694usize,
        id: "cf4cdad94fd880a7",
        pattern: "[\\p{Alpha}][\\p{Alnum}_]*",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.sql/share/classes/java/sql/SQLUtils.java",
        dialect: "java",
        native: Some(native_count_16),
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
            "regex parse error:\n    [\\p{Alpha}][\\p{Alnum}_]*\n                ^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 5770usize,
        id: "64a2e9c1e8cb6095",
        pattern: "[\\u0000-\\u001F\\u007F-\\u009F\\p{javaWhitespace}]",
        engine: "Kotlin Regex (Java Pattern)",
        url: "https://github.com/square/okhttp/blob/b830f03c8f161883e0213c22c170c3d1f5f5eaa6/okhttp/src/commonJvmAndroid/kotlin/okhttp3/HttpUrl.kt",
        dialect: "java",
        native: Some(native_count_17),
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
            "regex parse error:\n    [\\u0000-\\u001F\\u007F-\\u009F\\p{javaWhitespace}]\n                               ^^^^^^^^^^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 5784usize,
        id: "f1565b663b4eeeef",
        pattern: "[\\v\\h]",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/core/src/main/java/org/elasticsearch/xpack/core/security/authz/privilege/ApplicationPrivilege.java",
        dialect: "java",
        native: Some(native_count_18),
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
            "regex parse error:\n    [\\v\\h]\n       ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 5792usize,
        id: "dffff2a544a79697",
        pattern: "[\\w-%\\. \t]*",
        engine: "Java Pattern",
        url: "https://github.com/apache/kafka/blob/74e37d733b9515823c5100ce30ad1211f25a6b3f/clients/src/main/java/org/apache/kafka/common/utils/internals/Sanitizer.java",
        dialect: "java",
        native: Some(native_count_19),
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
            "regex parse error:\n    [\\w-%\\. \t]*\n     ^^\nerror: invalid range boundary, must be a literal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 5995usize,
        id: "1aa60028e2f93d3b",
        pattern: "[^\\p{L}|\\p{M}|\\s]|\\||\\p{InSpacing_Modifier_Letters}",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/core/src/main/java/org/elasticsearch/xpack/core/ml/inference/preprocessing/customwordembedding/FeatureUtils.java",
        dialect: "java",
        native: Some(native_count_20),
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
            "regex parse error:\n    [^\\p{L}|\\p{M}|\\s]|\\||\\p{InSpacing_Modifier_Letters}\n                         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 7285usize,
        id: "c69e4279ab5a2293",
        pattern: "\\G(\\d+)(y|Y|mo|MO|mO|Mo|w|W|d|D|h|H|s|S|ms|MS|mS|Ms|us|US|uS|Us|µs|µS|ns|NS|nS|Ns|m|M)",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/cql3/Duration.java",
        dialect: "java",
        native: Some(native_count_21),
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
            "regex parse error:\n    \\G(\\d+)(y|Y|mo|MO|mO|Mo|w|W|d|D|h|H|s|S|ms|MS|mS|Ms|us|US|uS|Us|µs|µS|ns|NS|nS|Ns|m|M)\n    ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 7291usize,
        id: "1a7e9d1d0212a21e",
        pattern: "\\G\\s*([ugoa]*)([+=-]+)([rwx]*)([,\\s]*)\\s*",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/fs/permission/UmaskParser.java",
        dialect: "java",
        native: Some(native_count_22),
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
            "regex parse error:\n    \\G\\s*([ugoa]*)([+=-]+)([rwx]*)([,\\s]*)\\s*\n    ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 7292usize,
        id: "5fa644242d41d514",
        pattern: "\\G\\s*([ugoa]*)([+=-]+)([rwxt]*)([,\\s]*)\\s*",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/fs/permission/RawParser.java",
        dialect: "java",
        native: Some(native_count_23),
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
            "regex parse error:\n    \\G\\s*([ugoa]*)([+=-]+)([rwxt]*)([,\\s]*)\\s*\n    ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 7290usize,
        id: "e5eaf826042e3a49",
        pattern: "\\G\\s*([ugoa]*)([+=-]+)([rwxXt]+)([,\\s]*)\\s*",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/fs/permission/ChmodParser.java",
        dialect: "java",
        native: Some(native_count_24),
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
            "regex parse error:\n    \\G\\s*([ugoa]*)([+=-]+)([rwxXt]+)([,\\s]*)\\s*\n    ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 7293usize,
        id: "3088b81d55ac581c",
        pattern: "\\Q*\\E+",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/federation/ldap/src/main/java/org/keycloak/storage/ldap/LDAPStorageProvider.java",
        dialect: "java",
        native: Some(native_count_25),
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
            "regex parse error:\n    \\Q*\\E+\n    ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 8125usize,
        id: "823145ffe057b9b4",
        pattern: "\\p{javaWhitespace}*(default)\\p{javaWhitespace}+",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.jshell/share/classes/jdk/jshell/Eval.java",
        dialect: "java",
        native: Some(native_count_26),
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
            "regex parse error:\n    \\p{javaWhitespace}*(default)\\p{javaWhitespace}+\n    ^^^^^^^^^^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 8112usize,
        id: "025b4505dbd8ca1a",
        pattern: "\\p{InCombiningDiacriticalMarks}+",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/structuralsearch/source/com/intellij/structuralsearch/MatchUtil.java",
        dialect: "java",
        native: Some(native_count_27),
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
            "regex parse error:\n    \\p{InCombiningDiacriticalMarks}+\n    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 8107usize,
        id: "0e022bca86a8b60d",
        pattern: "\\p{Alnum}+",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/main/java/edu/umd/cs/findbugs/detect/CrossSiteScripting.java",
        dialect: "java",
        native: Some(native_count_28),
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
            "regex parse error:\n    \\p{Alnum}+\n    ^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 8126usize,
        id: "743e8778f9cbe627",
        pattern: "\\p{javaWhitespace}+",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.base/share/classes/java/util/Scanner.java",
        dialect: "java",
        native: Some(native_count_29),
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
            "regex parse error:\n    \\p{javaWhitespace}+\n    ^^^^^^^^^^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 8717usize,
        id: "9801a85053870938",
        pattern: "^'($|[^\\p{Alnum}])",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/main/java/edu/umd/cs/findbugs/detect/FindSqlInjection.java",
        dialect: "java",
        native: Some(native_count_30),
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
            "regex parse error:\n    ^'($|[^\\p{Alnum}])\n           ^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 8756usize,
        id: "dc0d0f2173617203",
        pattern: "^(((\\p{Alnum}([\\p{Alnum}-]*\\p{Alnum})?\\.)*\\p{Alnum}([\\p{Alnum}-]*\\p{Alnum})?)/)?\\p{Alpha}([\\w.-]*)$",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-yarn-project/hadoop-yarn/hadoop-yarn-api/src/main/java/org/apache/hadoop/yarn/util/resource/ResourceUtils.java",
        dialect: "java",
        native: Some(native_count_31),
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
            "regex parse error:\n    ^(((\\p{Alnum}([\\p{Alnum}-]*\\p{Alnum})?\\.)*\\p{Alnum}([\\p{Alnum}-]*\\p{Alnum})?)/)?\\p{Alpha}([\\w.-]*)$\n        ^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_e11e8e4caa8df6f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E11E8E4CAA8DF6F7,
        GROUP_NAME,
        "count_java_p_alnum_2_p_e11e8e4caa8df6f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e11e8e4caa8df6f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e11e8e4caa8df6f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e11e8e4caa8df6f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e11e8e4caa8df6f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e11e8e4caa8df6f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e11e8e4caa8df6f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e11e8e4caa8df6f7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e11e8e4caa8df6f7)]
    #[bench::space_run(args = (8usize), setup = setup_native_e11e8e4caa8df6f7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e11e8e4caa8df6f7)]
    #[bench::alternating(args = (10usize), setup = setup_native_e11e8e4caa8df6f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e11e8e4caa8df6f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e11e8e4caa8df6f7)]
    fn native_e11e8e4caa8df6f7(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e11e8e4caa8df6f7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4e63c5720a3c275c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4E63C5720A3C275C,
        GROUP_NAME,
        "count_java_p_alnum_4e63c5720a3c275c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4e63c5720a3c275c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4e63c5720a3c275c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4e63c5720a3c275c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4e63c5720a3c275c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4e63c5720a3c275c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4e63c5720a3c275c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4e63c5720a3c275c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4e63c5720a3c275c)]
    #[bench::space_run(args = (8usize), setup = setup_native_4e63c5720a3c275c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4e63c5720a3c275c)]
    #[bench::alternating(args = (10usize), setup = setup_native_4e63c5720a3c275c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4e63c5720a3c275c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4e63c5720a3c275c)]
    fn native_4e63c5720a3c275c(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4e63c5720a3c275c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2e8dadc2a304ddb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2E8DADC2A304DDB8,
        GROUP_NAME,
        "count_java_javascript_qhistory_go_1_2e8dadc2a304ddb8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2e8dadc2a304ddb8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2e8dadc2a304ddb8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2e8dadc2a304ddb8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2e8dadc2a304ddb8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2e8dadc2a304ddb8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2e8dadc2a304ddb8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2e8dadc2a304ddb8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2e8dadc2a304ddb8)]
    #[bench::space_run(args = (8usize), setup = setup_native_2e8dadc2a304ddb8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2e8dadc2a304ddb8)]
    #[bench::alternating(args = (10usize), setup = setup_native_2e8dadc2a304ddb8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2e8dadc2a304ddb8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2e8dadc2a304ddb8)]
    fn native_2e8dadc2a304ddb8(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2e8dadc2a304ddb8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8e9909ba024735e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8E9909BA024735E9,
        GROUP_NAME,
        "count_java_p_alnum_8e9909ba024735e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8e9909ba024735e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8e9909ba024735e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8e9909ba024735e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8e9909ba024735e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8e9909ba024735e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8e9909ba024735e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8e9909ba024735e9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8e9909ba024735e9)]
    #[bench::space_run(args = (8usize), setup = setup_native_8e9909ba024735e9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8e9909ba024735e9)]
    #[bench::alternating(args = (10usize), setup = setup_native_8e9909ba024735e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8e9909ba024735e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8e9909ba024735e9)]
    fn native_8e9909ba024735e9(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8e9909ba024735e9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3a296888928542c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3A296888928542C8,
        GROUP_NAME,
        "count_java_lambda_0x_p_xdigit_3a296888928542c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3a296888928542c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3a296888928542c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3a296888928542c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3a296888928542c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3a296888928542c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3a296888928542c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3a296888928542c8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3a296888928542c8)]
    #[bench::space_run(args = (8usize), setup = setup_native_3a296888928542c8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3a296888928542c8)]
    #[bench::alternating(args = (10usize), setup = setup_native_3a296888928542c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3a296888928542c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3a296888928542c8)]
    fn native_3a296888928542c8(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3a296888928542c8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_49bd18ce0d4c7117(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_49BD18CE0D4C7117,
        GROUP_NAME,
        "count_java_lambda_d_0x_p_49bd18ce0d4c7117"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_49bd18ce0d4c7117)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_49bd18ce0d4c7117)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_49bd18ce0d4c7117)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_49bd18ce0d4c7117)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_49bd18ce0d4c7117)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_49bd18ce0d4c7117)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_49bd18ce0d4c7117)]
    #[bench::zero_run(args = (7usize), setup = setup_native_49bd18ce0d4c7117)]
    #[bench::space_run(args = (8usize), setup = setup_native_49bd18ce0d4c7117)]
    #[bench::newline_run(args = (9usize), setup = setup_native_49bd18ce0d4c7117)]
    #[bench::alternating(args = (10usize), setup = setup_native_49bd18ce0d4c7117)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_49bd18ce0d4c7117)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_49bd18ce0d4c7117)]
    fn native_49bd18ce0d4c7117(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_49bd18ce0d4c7117"
        );
        std::hint::black_box(result)
    }
    fn setup_native_07caa32030912a96(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_07CAA32030912A96,
        GROUP_NAME,
        "count_java_p_print_p_print_07caa32030912a96"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_07caa32030912a96)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_07caa32030912a96)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_07caa32030912a96)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_07caa32030912a96)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_07caa32030912a96)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_07caa32030912a96)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_07caa32030912a96)]
    #[bench::zero_run(args = (7usize), setup = setup_native_07caa32030912a96)]
    #[bench::space_run(args = (8usize), setup = setup_native_07caa32030912a96)]
    #[bench::newline_run(args = (9usize), setup = setup_native_07caa32030912a96)]
    #[bench::alternating(args = (10usize), setup = setup_native_07caa32030912a96)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_07caa32030912a96)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_07caa32030912a96)]
    fn native_07caa32030912a96(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_07caa32030912a96"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cce37fa43033bac5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CCE37FA43033BAC5,
        GROUP_NAME,
        "count_java_p_xdigit_2_p_cce37fa43033bac5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cce37fa43033bac5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cce37fa43033bac5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cce37fa43033bac5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cce37fa43033bac5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cce37fa43033bac5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cce37fa43033bac5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cce37fa43033bac5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cce37fa43033bac5)]
    #[bench::space_run(args = (8usize), setup = setup_native_cce37fa43033bac5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cce37fa43033bac5)]
    #[bench::alternating(args = (10usize), setup = setup_native_cce37fa43033bac5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cce37fa43033bac5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cce37fa43033bac5)]
    fn native_cce37fa43033bac5(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cce37fa43033bac5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d6f0e84f1e8d110b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D6F0E84F1E8D110B,
        GROUP_NAME,
        "count_java_p_xdigit_2_p_d6f0e84f1e8d110b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d6f0e84f1e8d110b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d6f0e84f1e8d110b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d6f0e84f1e8d110b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d6f0e84f1e8d110b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d6f0e84f1e8d110b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d6f0e84f1e8d110b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d6f0e84f1e8d110b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d6f0e84f1e8d110b)]
    #[bench::space_run(args = (8usize), setup = setup_native_d6f0e84f1e8d110b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d6f0e84f1e8d110b)]
    #[bench::alternating(args = (10usize), setup = setup_native_d6f0e84f1e8d110b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d6f0e84f1e8d110b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d6f0e84f1e8d110b)]
    fn native_d6f0e84f1e8d110b(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d6f0e84f1e8d110b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cc16bd79d1b8fea5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CC16BD79D1B8FEA5,
        GROUP_NAME,
        "count_java_p_alpha_p_alnum_cc16bd79d1b8fea5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cc16bd79d1b8fea5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cc16bd79d1b8fea5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cc16bd79d1b8fea5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cc16bd79d1b8fea5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cc16bd79d1b8fea5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cc16bd79d1b8fea5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cc16bd79d1b8fea5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cc16bd79d1b8fea5)]
    #[bench::space_run(args = (8usize), setup = setup_native_cc16bd79d1b8fea5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cc16bd79d1b8fea5)]
    #[bench::alternating(args = (10usize), setup = setup_native_cc16bd79d1b8fea5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cc16bd79d1b8fea5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cc16bd79d1b8fea5)]
    fn native_cc16bd79d1b8fea5(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cc16bd79d1b8fea5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b99bc3ac47acdfd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B99BC3AC47ACDFD1,
        GROUP_NAME,
        "count_java_keyspace_w_tablename_w_b99bc3ac47acdfd1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b99bc3ac47acdfd1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b99bc3ac47acdfd1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b99bc3ac47acdfd1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b99bc3ac47acdfd1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b99bc3ac47acdfd1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b99bc3ac47acdfd1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b99bc3ac47acdfd1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b99bc3ac47acdfd1)]
    #[bench::space_run(args = (8usize), setup = setup_native_b99bc3ac47acdfd1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b99bc3ac47acdfd1)]
    #[bench::alternating(args = (10usize), setup = setup_native_b99bc3ac47acdfd1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b99bc3ac47acdfd1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b99bc3ac47acdfd1)]
    fn native_b99bc3ac47acdfd1(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b99bc3ac47acdfd1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_22988102ff0e493a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_22988102FF0E493A,
        GROUP_NAME,
        "count_java_p_javadigit_0_9_22988102ff0e493a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_22988102ff0e493a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_22988102ff0e493a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_22988102ff0e493a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_22988102ff0e493a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_22988102ff0e493a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_22988102ff0e493a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_22988102ff0e493a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_22988102ff0e493a)]
    #[bench::space_run(args = (8usize), setup = setup_native_22988102ff0e493a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_22988102ff0e493a)]
    #[bench::alternating(args = (10usize), setup = setup_native_22988102ff0e493a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_22988102ff0e493a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_22988102ff0e493a)]
    fn native_22988102ff0e493a(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_22988102ff0e493a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4352e9cd86df7916(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4352E9CD86DF7916,
        GROUP_NAME,
        "count_java_p_alnum_4352e9cd86df7916"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4352e9cd86df7916)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4352e9cd86df7916)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4352e9cd86df7916)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4352e9cd86df7916)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4352e9cd86df7916)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4352e9cd86df7916)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4352e9cd86df7916)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4352e9cd86df7916)]
    #[bench::space_run(args = (8usize), setup = setup_native_4352e9cd86df7916)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4352e9cd86df7916)]
    #[bench::alternating(args = (10usize), setup = setup_native_4352e9cd86df7916)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4352e9cd86df7916)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4352e9cd86df7916)]
    fn native_4352e9cd86df7916(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4352e9cd86df7916"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2975250d99158d8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2975250D99158D8C,
        GROUP_NAME,
        "count_java_p_blank_p_punct_2975250d99158d8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2975250d99158d8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2975250d99158d8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2975250d99158d8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2975250d99158d8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2975250d99158d8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2975250d99158d8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2975250d99158d8c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2975250d99158d8c)]
    #[bench::space_run(args = (8usize), setup = setup_native_2975250d99158d8c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2975250d99158d8c)]
    #[bench::alternating(args = (10usize), setup = setup_native_2975250d99158d8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2975250d99158d8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2975250d99158d8c)]
    fn native_2975250d99158d8c(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2975250d99158d8c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_473f5beec2817f34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_473F5BEEC2817F34,
        GROUP_NAME,
        "count_java_p_javalowercase_p_javaupperc_473f5beec2817f34"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_473f5beec2817f34)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_473f5beec2817f34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_473f5beec2817f34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_473f5beec2817f34)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_473f5beec2817f34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_473f5beec2817f34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_473f5beec2817f34)]
    #[bench::zero_run(args = (7usize), setup = setup_native_473f5beec2817f34)]
    #[bench::space_run(args = (8usize), setup = setup_native_473f5beec2817f34)]
    #[bench::newline_run(args = (9usize), setup = setup_native_473f5beec2817f34)]
    #[bench::alternating(args = (10usize), setup = setup_native_473f5beec2817f34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_473f5beec2817f34)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_473f5beec2817f34)]
    fn native_473f5beec2817f34(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_473f5beec2817f34"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf4cdad94fd880a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF4CDAD94FD880A7,
        GROUP_NAME,
        "count_java_p_alpha_p_alnum_cf4cdad94fd880a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf4cdad94fd880a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf4cdad94fd880a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf4cdad94fd880a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf4cdad94fd880a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf4cdad94fd880a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf4cdad94fd880a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf4cdad94fd880a7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf4cdad94fd880a7)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf4cdad94fd880a7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf4cdad94fd880a7)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf4cdad94fd880a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf4cdad94fd880a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf4cdad94fd880a7)]
    fn native_cf4cdad94fd880a7(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf4cdad94fd880a7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_64a2e9c1e8cb6095(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_64A2E9C1E8CB6095,
        GROUP_NAME,
        "count_java_u0000_u001f_u007f_u009f_64a2e9c1e8cb6095"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_64a2e9c1e8cb6095)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_64a2e9c1e8cb6095)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_64a2e9c1e8cb6095)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_64a2e9c1e8cb6095)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_64a2e9c1e8cb6095)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_64a2e9c1e8cb6095)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_64a2e9c1e8cb6095)]
    #[bench::zero_run(args = (7usize), setup = setup_native_64a2e9c1e8cb6095)]
    #[bench::space_run(args = (8usize), setup = setup_native_64a2e9c1e8cb6095)]
    #[bench::newline_run(args = (9usize), setup = setup_native_64a2e9c1e8cb6095)]
    #[bench::alternating(args = (10usize), setup = setup_native_64a2e9c1e8cb6095)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_64a2e9c1e8cb6095)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_64a2e9c1e8cb6095)]
    fn native_64a2e9c1e8cb6095(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_64a2e9c1e8cb6095"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f1565b663b4eeeef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F1565B663B4EEEEF, GROUP_NAME, "count_java_v_h_f1565b663b4eeeef")]
    #[bench::empty(args = (0usize), setup = setup_native_f1565b663b4eeeef)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f1565b663b4eeeef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f1565b663b4eeeef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f1565b663b4eeeef)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f1565b663b4eeeef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f1565b663b4eeeef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f1565b663b4eeeef)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f1565b663b4eeeef)]
    #[bench::space_run(args = (8usize), setup = setup_native_f1565b663b4eeeef)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f1565b663b4eeeef)]
    #[bench::alternating(args = (10usize), setup = setup_native_f1565b663b4eeeef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f1565b663b4eeeef)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f1565b663b4eeeef)]
    fn native_f1565b663b4eeeef(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f1565b663b4eeeef"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dffff2a544a79697(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_DFFFF2A544A79697, GROUP_NAME, "count_java_w_dffff2a544a79697")]
    #[bench::empty(args = (0usize), setup = setup_native_dffff2a544a79697)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dffff2a544a79697)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dffff2a544a79697)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dffff2a544a79697)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dffff2a544a79697)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dffff2a544a79697)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dffff2a544a79697)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dffff2a544a79697)]
    #[bench::space_run(args = (8usize), setup = setup_native_dffff2a544a79697)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dffff2a544a79697)]
    #[bench::alternating(args = (10usize), setup = setup_native_dffff2a544a79697)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dffff2a544a79697)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dffff2a544a79697)]
    fn native_dffff2a544a79697(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dffff2a544a79697"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1aa60028e2f93d3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1AA60028E2F93D3B,
        GROUP_NAME,
        "count_java_p_l_p_m_1aa60028e2f93d3b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1aa60028e2f93d3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1aa60028e2f93d3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1aa60028e2f93d3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1aa60028e2f93d3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1aa60028e2f93d3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1aa60028e2f93d3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1aa60028e2f93d3b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1aa60028e2f93d3b)]
    #[bench::space_run(args = (8usize), setup = setup_native_1aa60028e2f93d3b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1aa60028e2f93d3b)]
    #[bench::alternating(args = (10usize), setup = setup_native_1aa60028e2f93d3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1aa60028e2f93d3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1aa60028e2f93d3b)]
    fn native_1aa60028e2f93d3b(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1aa60028e2f93d3b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c69e4279ab5a2293(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C69E4279AB5A2293,
        GROUP_NAME,
        "count_java_g_d_y_y_c69e4279ab5a2293"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c69e4279ab5a2293)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c69e4279ab5a2293)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c69e4279ab5a2293)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c69e4279ab5a2293)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c69e4279ab5a2293)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c69e4279ab5a2293)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c69e4279ab5a2293)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c69e4279ab5a2293)]
    #[bench::space_run(args = (8usize), setup = setup_native_c69e4279ab5a2293)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c69e4279ab5a2293)]
    #[bench::alternating(args = (10usize), setup = setup_native_c69e4279ab5a2293)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c69e4279ab5a2293)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c69e4279ab5a2293)]
    fn native_c69e4279ab5a2293(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c69e4279ab5a2293"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1a7e9d1d0212a21e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1A7E9D1D0212A21E,
        GROUP_NAME,
        "count_java_g_s_ugoa_rwx_1a7e9d1d0212a21e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1a7e9d1d0212a21e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1a7e9d1d0212a21e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1a7e9d1d0212a21e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1a7e9d1d0212a21e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1a7e9d1d0212a21e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1a7e9d1d0212a21e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1a7e9d1d0212a21e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1a7e9d1d0212a21e)]
    #[bench::space_run(args = (8usize), setup = setup_native_1a7e9d1d0212a21e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1a7e9d1d0212a21e)]
    #[bench::alternating(args = (10usize), setup = setup_native_1a7e9d1d0212a21e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1a7e9d1d0212a21e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1a7e9d1d0212a21e)]
    fn native_1a7e9d1d0212a21e(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1a7e9d1d0212a21e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5fa644242d41d514(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5FA644242D41D514,
        GROUP_NAME,
        "count_java_g_s_ugoa_rwxt_5fa644242d41d514"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5fa644242d41d514)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5fa644242d41d514)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5fa644242d41d514)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5fa644242d41d514)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5fa644242d41d514)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5fa644242d41d514)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5fa644242d41d514)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5fa644242d41d514)]
    #[bench::space_run(args = (8usize), setup = setup_native_5fa644242d41d514)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5fa644242d41d514)]
    #[bench::alternating(args = (10usize), setup = setup_native_5fa644242d41d514)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5fa644242d41d514)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5fa644242d41d514)]
    fn native_5fa644242d41d514(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5fa644242d41d514"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e5eaf826042e3a49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E5EAF826042E3A49,
        GROUP_NAME,
        "count_java_g_s_ugoa_rwxxt_e5eaf826042e3a49"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e5eaf826042e3a49)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e5eaf826042e3a49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e5eaf826042e3a49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e5eaf826042e3a49)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e5eaf826042e3a49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e5eaf826042e3a49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e5eaf826042e3a49)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e5eaf826042e3a49)]
    #[bench::space_run(args = (8usize), setup = setup_native_e5eaf826042e3a49)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e5eaf826042e3a49)]
    #[bench::alternating(args = (10usize), setup = setup_native_e5eaf826042e3a49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e5eaf826042e3a49)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e5eaf826042e3a49)]
    fn native_e5eaf826042e3a49(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e5eaf826042e3a49"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3088b81d55ac581c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_3088B81D55AC581C, GROUP_NAME, "count_java_q_e_3088b81d55ac581c")]
    #[bench::empty(args = (0usize), setup = setup_native_3088b81d55ac581c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3088b81d55ac581c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3088b81d55ac581c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3088b81d55ac581c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3088b81d55ac581c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3088b81d55ac581c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3088b81d55ac581c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3088b81d55ac581c)]
    #[bench::space_run(args = (8usize), setup = setup_native_3088b81d55ac581c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3088b81d55ac581c)]
    #[bench::alternating(args = (10usize), setup = setup_native_3088b81d55ac581c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3088b81d55ac581c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3088b81d55ac581c)]
    fn native_3088b81d55ac581c(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3088b81d55ac581c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_823145ffe057b9b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_823145FFE057B9B4,
        GROUP_NAME,
        "count_java_p_javawhitespace_default_p_823145ffe057b9b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_823145ffe057b9b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_823145ffe057b9b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_823145ffe057b9b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_823145ffe057b9b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_823145ffe057b9b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_823145ffe057b9b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_823145ffe057b9b4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_823145ffe057b9b4)]
    #[bench::space_run(args = (8usize), setup = setup_native_823145ffe057b9b4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_823145ffe057b9b4)]
    #[bench::alternating(args = (10usize), setup = setup_native_823145ffe057b9b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_823145ffe057b9b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_823145ffe057b9b4)]
    fn native_823145ffe057b9b4(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_823145ffe057b9b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_025b4505dbd8ca1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_025B4505DBD8CA1A,
        GROUP_NAME,
        "count_java_p_incombiningdiacriticalmark_025b4505dbd8ca1a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_025b4505dbd8ca1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_025b4505dbd8ca1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_025b4505dbd8ca1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_025b4505dbd8ca1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_025b4505dbd8ca1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_025b4505dbd8ca1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_025b4505dbd8ca1a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_025b4505dbd8ca1a)]
    #[bench::space_run(args = (8usize), setup = setup_native_025b4505dbd8ca1a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_025b4505dbd8ca1a)]
    #[bench::alternating(args = (10usize), setup = setup_native_025b4505dbd8ca1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_025b4505dbd8ca1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_025b4505dbd8ca1a)]
    fn native_025b4505dbd8ca1a(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_025b4505dbd8ca1a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0e022bca86a8b60d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0E022BCA86A8B60D,
        GROUP_NAME,
        "count_java_p_alnum_0e022bca86a8b60d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0e022bca86a8b60d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0e022bca86a8b60d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0e022bca86a8b60d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0e022bca86a8b60d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0e022bca86a8b60d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0e022bca86a8b60d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0e022bca86a8b60d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0e022bca86a8b60d)]
    #[bench::space_run(args = (8usize), setup = setup_native_0e022bca86a8b60d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0e022bca86a8b60d)]
    #[bench::alternating(args = (10usize), setup = setup_native_0e022bca86a8b60d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0e022bca86a8b60d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0e022bca86a8b60d)]
    fn native_0e022bca86a8b60d(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0e022bca86a8b60d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_743e8778f9cbe627(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_743E8778F9CBE627,
        GROUP_NAME,
        "count_java_p_javawhitespace_743e8778f9cbe627"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_743e8778f9cbe627)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_743e8778f9cbe627)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_743e8778f9cbe627)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_743e8778f9cbe627)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_743e8778f9cbe627)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_743e8778f9cbe627)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_743e8778f9cbe627)]
    #[bench::zero_run(args = (7usize), setup = setup_native_743e8778f9cbe627)]
    #[bench::space_run(args = (8usize), setup = setup_native_743e8778f9cbe627)]
    #[bench::newline_run(args = (9usize), setup = setup_native_743e8778f9cbe627)]
    #[bench::alternating(args = (10usize), setup = setup_native_743e8778f9cbe627)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_743e8778f9cbe627)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_743e8778f9cbe627)]
    fn native_743e8778f9cbe627(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_743e8778f9cbe627"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9801a85053870938(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9801A85053870938,
        GROUP_NAME,
        "count_java_p_alnum_9801a85053870938"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9801a85053870938)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9801a85053870938)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9801a85053870938)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9801a85053870938)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9801a85053870938)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9801a85053870938)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9801a85053870938)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9801a85053870938)]
    #[bench::space_run(args = (8usize), setup = setup_native_9801a85053870938)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9801a85053870938)]
    #[bench::alternating(args = (10usize), setup = setup_native_9801a85053870938)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9801a85053870938)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9801a85053870938)]
    fn native_9801a85053870938(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9801a85053870938"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dc0d0f2173617203(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DC0D0F2173617203,
        GROUP_NAME,
        "count_java_p_alnum_p_alnum_dc0d0f2173617203"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dc0d0f2173617203)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dc0d0f2173617203)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dc0d0f2173617203)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dc0d0f2173617203)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dc0d0f2173617203)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dc0d0f2173617203)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dc0d0f2173617203)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dc0d0f2173617203)]
    #[bench::space_run(args = (8usize), setup = setup_native_dc0d0f2173617203)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dc0d0f2173617203)]
    #[bench::alternating(args = (10usize), setup = setup_native_dc0d0f2173617203)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dc0d0f2173617203)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dc0d0f2173617203)]
    fn native_dc0d0f2173617203(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dc0d0f2173617203"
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
                criterion::BenchmarkId::new(NATIVE_E11E8E4CAA8DF6F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e11e8e4caa8df6f7(regime);
                    bencher.iter(|| native_e11e8e4caa8df6f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4E63C5720A3C275C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4e63c5720a3c275c(regime);
                    bencher.iter(|| native_4e63c5720a3c275c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2E8DADC2A304DDB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2e8dadc2a304ddb8(regime);
                    bencher.iter(|| native_2e8dadc2a304ddb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8E9909BA024735E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8e9909ba024735e9(regime);
                    bencher.iter(|| native_8e9909ba024735e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3A296888928542C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3a296888928542c8(regime);
                    bencher.iter(|| native_3a296888928542c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_49BD18CE0D4C7117.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_49bd18ce0d4c7117(regime);
                    bencher.iter(|| native_49bd18ce0d4c7117(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_07CAA32030912A96.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_07caa32030912a96(regime);
                    bencher.iter(|| native_07caa32030912a96(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CCE37FA43033BAC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cce37fa43033bac5(regime);
                    bencher.iter(|| native_cce37fa43033bac5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D6F0E84F1E8D110B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d6f0e84f1e8d110b(regime);
                    bencher.iter(|| native_d6f0e84f1e8d110b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CC16BD79D1B8FEA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cc16bd79d1b8fea5(regime);
                    bencher.iter(|| native_cc16bd79d1b8fea5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B99BC3AC47ACDFD1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b99bc3ac47acdfd1(regime);
                    bencher.iter(|| native_b99bc3ac47acdfd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_22988102FF0E493A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_22988102ff0e493a(regime);
                    bencher.iter(|| native_22988102ff0e493a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4352E9CD86DF7916.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4352e9cd86df7916(regime);
                    bencher.iter(|| native_4352e9cd86df7916(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2975250D99158D8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2975250d99158d8c(regime);
                    bencher.iter(|| native_2975250d99158d8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_473F5BEEC2817F34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_473f5beec2817f34(regime);
                    bencher.iter(|| native_473f5beec2817f34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF4CDAD94FD880A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf4cdad94fd880a7(regime);
                    bencher.iter(|| native_cf4cdad94fd880a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_64A2E9C1E8CB6095.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_64a2e9c1e8cb6095(regime);
                    bencher.iter(|| native_64a2e9c1e8cb6095(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F1565B663B4EEEEF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f1565b663b4eeeef(regime);
                    bencher.iter(|| native_f1565b663b4eeeef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DFFFF2A544A79697.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dffff2a544a79697(regime);
                    bencher.iter(|| native_dffff2a544a79697(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1AA60028E2F93D3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1aa60028e2f93d3b(regime);
                    bencher.iter(|| native_1aa60028e2f93d3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C69E4279AB5A2293.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c69e4279ab5a2293(regime);
                    bencher.iter(|| native_c69e4279ab5a2293(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1A7E9D1D0212A21E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1a7e9d1d0212a21e(regime);
                    bencher.iter(|| native_1a7e9d1d0212a21e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5FA644242D41D514.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5fa644242d41d514(regime);
                    bencher.iter(|| native_5fa644242d41d514(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E5EAF826042E3A49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e5eaf826042e3a49(regime);
                    bencher.iter(|| native_e5eaf826042e3a49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3088B81D55AC581C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3088b81d55ac581c(regime);
                    bencher.iter(|| native_3088b81d55ac581c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_823145FFE057B9B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_823145ffe057b9b4(regime);
                    bencher.iter(|| native_823145ffe057b9b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_025B4505DBD8CA1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_025b4505dbd8ca1a(regime);
                    bencher.iter(|| native_025b4505dbd8ca1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0E022BCA86A8B60D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0e022bca86a8b60d(regime);
                    bencher.iter(|| native_0e022bca86a8b60d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_743E8778F9CBE627.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_743e8778f9cbe627(regime);
                    bencher.iter(|| native_743e8778f9cbe627(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9801A85053870938.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9801a85053870938(regime);
                    bencher.iter(|| native_9801a85053870938(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DC0D0F2173617203.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dc0d0f2173617203(regime);
                    bencher.iter(|| native_dc0d0f2173617203(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_E11E8E4CAA8DF6F7 , NATIVE_4E63C5720A3C275C , NATIVE_2E8DADC2A304DDB8 , NATIVE_8E9909BA024735E9 , NATIVE_3A296888928542C8 , NATIVE_49BD18CE0D4C7117 , NATIVE_07CAA32030912A96 , NATIVE_CCE37FA43033BAC5 , NATIVE_D6F0E84F1E8D110B , NATIVE_CC16BD79D1B8FEA5 , NATIVE_B99BC3AC47ACDFD1 , NATIVE_22988102FF0E493A , NATIVE_4352E9CD86DF7916 , NATIVE_2975250D99158D8C , NATIVE_473F5BEEC2817F34 , NATIVE_CF4CDAD94FD880A7 , NATIVE_64A2E9C1E8CB6095 , NATIVE_F1565B663B4EEEEF , NATIVE_DFFFF2A544A79697 , NATIVE_1AA60028E2F93D3B , NATIVE_C69E4279AB5A2293 , NATIVE_1A7E9D1D0212A21E , NATIVE_5FA644242D41D514 , NATIVE_E5EAF826042E3A49 , NATIVE_3088B81D55AC581C , NATIVE_823145FFE057B9B4 , NATIVE_025B4505DBD8CA1A , NATIVE_0E022BCA86A8B60D , NATIVE_743E8778F9CBE627 , NATIVE_9801A85053870938 , NATIVE_DC0D0F2173617203] , } , } ,);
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
