//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_repeat_unicode_007";
regexity::regex!(Native0, "\\n\\s*?\\n\\s*", dialect = Java);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\n\\s*?\\n\\s*", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "/iframe[0-9-.a-z_]*.html", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "/iframe[0-9-.a-z_]*.html", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "//[\t ]*noinspection .*", dialect = Java);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "//[\t ]*noinspection .*", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "\\(\\s*(-?\\w+)\\s*,\\s*(-?\\w+)\\s*\\]",
    dialect = Java
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "\\(\\s*(-?\\w+)\\s*,\\s*(-?\\w+)\\s*\\]",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "next.*", dialect = Java);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "next.*", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "---\\s*", dialect = Java);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "---\\s*", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "ml\\.get_.*", dialect = Java);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "ml\\.get_.*", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "HTTP/.*", dialect = Java);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "HTTP/.*", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "val\\$.*", dialect = Java);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "val\\$.*", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "hadoop-client-api.*", dialect = Java);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "hadoop-client-api.*", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\u{1b}\\[[;\\d]*[ -/]*[@-~]", dialect = Java);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\u{1b}\\[[;\\d]*[ -/]*[@-~]", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "HELP\\s*;?", dialect = Java);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "HELP\\s*;?", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "CLEAR\\s*;?", dialect = Java);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "CLEAR\\s*;?", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "150 Opening .*\\((\\d+) bytes\\).",
    dialect = Java
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "150 Opening .*\\((\\d+) bytes\\).", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "listener\\.name\\.[^.]*\\.(.*)", dialect = Java);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "listener\\.name\\.[^.]*\\.(.*)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "/[^/^.]*/[.][.]/", dialect = Java);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "/[^/^.]*/[.][.]/", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\{[^\\}]*\\}", dialect = Java);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\{[^\\}]*\\}", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "<[^>]*>", dialect = Java);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "<[^>]*>", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\[[^]]*]", dialect = Java);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\[[^]]*]", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\n\\s*\\*", dialect = Java);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\n\\s*\\*", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "GNU LESSER GENERAL PUBLIC LICENSE.*Version 3",
    dialect = Java
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "GNU LESSER GENERAL PUBLIC LICENSE.*Version 3",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\\*\\*\\*\\s*failed to import\\s+extension\\s+([a-zA-z0-9\\.-]+).*",
    dialect = Java
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\\*\\*\\*\\s*failed to import\\s+extension\\s+([a-zA-z0-9\\.-]+).*",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "Apache.*License.*[vV]ersion.*2\\.0",
    dialect = Java
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "Apache.*License.*[vV]ersion.*2\\.0", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "Mozilla\\s*Public\\s*License\\s*Version\\s*2\\.0",
    dialect = Java
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "Mozilla\\s*Public\\s*License\\s*Version\\s*2\\.0",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\(R\\)eject.*\\?\\s?", dialect = Java);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\(R\\)eject.*\\?\\s?", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "227 .* \\(?(\\d{1,3},\\d{1,3},\\d{1,3},\\d{1,3}),(\\d{1,3}),(\\d{1,3})\\)?",
    dialect = Java
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "227 .* \\(?(\\d{1,3},\\d{1,3},\\d{1,3},\\d{1,3}),(\\d{1,3}),(\\d{1,3})\\)?",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\{\\{[^{}]*}[^}]", dialect = Java);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\{\\{[^{}]*}[^}]", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "COMMON DEVELOPMENT AND DISTRIBUTION LICENSE.*Version 1.0",
    dialect = Java
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "COMMON DEVELOPMENT AND DISTRIBUTION LICENSE.*Version 1.0",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "COMMON DEVELOPMENT AND DISTRIBUTION LICENSE.*Version 1.1",
    dialect = Java
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "COMMON DEVELOPMENT AND DISTRIBUTION LICENSE.*Version 1.1",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "Mozilla Public License.*Version 1.1",
    dialect = Java
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "Mozilla Public License.*Version 1.1",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "GNU LESSER GENERAL PUBLIC LICENSE.*Version 2.1",
    dialect = Java
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "GNU LESSER GENERAL PUBLIC LICENSE.*Version 2.1",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "SHOT *\\(private.*\\)", dialect = Java);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "SHOT *\\(private.*\\)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 8091usize,
        id: "daa61ae9b0618980",
        pattern: "\\n\\s*?\\n\\s*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/grazie/src/main/kotlin/com/intellij/grazie/text/PlainTextExtractor.java",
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
        index: 3634usize,
        id: "7a48af41217f1bb1",
        pattern: "/iframe[0-9-.a-z_]*.html",
        engine: "Java Pattern",
        url: "https://github.com/spring-projects/spring-framework/blob/b28569119fe7193adb4035d156b00b701c810a89/spring-websocket/src/main/java/org/springframework/web/socket/sockjs/support/AbstractSockJsService.java",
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
        index: 3588usize,
        id: "e5d567223086a0a1",
        pattern: "//[\t ]*noinspection .*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/java/java-impl/src/com/siyeh/ipp/comment/EndOfLineCommentPredicate.java",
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
        index: 6535usize,
        id: "ade73f9f6568f738",
        pattern: "\\(\\s*(-?\\w+)\\s*,\\s*(-?\\w+)\\s*\\]",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/service/Rebuild.java",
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
        index: 13581usize,
        id: "4f7d703129f496c8",
        pattern: "next.*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/java/java-analysis-impl/src/com/siyeh/ig/psiutils/IteratorUtils.java",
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
        index: 3334usize,
        id: "adc4dfa2f5de3877",
        pattern: "---\\s*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/vcs-impl/src/com/intellij/openapi/diff/impl/patch/PatchFileHeaderParser.java",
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
        index: 13550usize,
        id: "b065f2c373efff9f",
        pattern: "ml\\.get_.*",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/ml/qa/ml-with-security/src/yamlRestTest/java/org/elasticsearch/smoketest/MlWithSecurityUserRoleIT.java",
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
        index: 4876usize,
        id: "b3d994eef399d04e",
        pattern: "HTTP/.*",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-auth/src/main/java/org/apache/hadoop/security/authentication/server/KerberosAuthenticationHandler.java",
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
        index: 13875usize,
        id: "b84efba7026defc4",
        pattern: "val\\$.*",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/main/java/edu/umd/cs/findbugs/detect/FindPotentialSecurityCheckBasedOnUntrustedSource.java",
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
        index: 13344usize,
        id: "f3eda52fe81f3e89",
        pattern: "hadoop-client-api.*",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/build-tools-internal/src/main/java/org/elasticsearch/gradle/internal/dependencies/patches/hdfs/HdfsClassPatcher.java",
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
        index: 83usize,
        id: "a344d3113cada4e1",
        pattern: "\u{1b}\\[[;\\d]*[ -/]*[@-~]",
        engine: "Java Pattern",
        url: "https://github.com/apache/maven/blob/fc2cca364d269d77df24aea14ffcd92eba1105ad/its/core-it-support/maven-it-helper/src/main/java/org/apache/maven/it/Verifier.java",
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
        index: 4869usize,
        id: "0ba03674cb3ecfed",
        pattern: "HELP\\s*;?",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-table/flink-table-planner/src/main/java/org/apache/flink/table/planner/parse/HelpOperationParseStrategy.java",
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
        index: 4738usize,
        id: "7b3529b5a01e6ea5",
        pattern: "CLEAR\\s*;?",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-table/flink-table-planner/src/main/java/org/apache/flink/table/planner/parse/ClearOperationParseStrategy.java",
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
        index: 3697usize,
        id: "95568c5423f43d55",
        pattern: "150 Opening .*\\((\\d+) bytes\\).",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.base/share/classes/sun/net/ftp/impl/FtpClient.java",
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
        index: 13523usize,
        id: "ee68fd49a4eea12d",
        pattern: "listener\\.name\\.[^.]*\\.(.*)",
        engine: "Java Pattern",
        url: "https://github.com/apache/kafka/blob/74e37d733b9515823c5100ce30ad1211f25a6b3f/server/src/main/java/org/apache/kafka/server/config/DynamicBrokerConfig.java",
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
        index: 3596usize,
        id: "18685f8334c02155",
        pattern: "/[^/^.]*/[.][.]/",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/lang-impl/src/com/intellij/codeInsight/documentation/AbstractExternalFilter.java",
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
        index: 8491usize,
        id: "2412eab49db16caa",
        pattern: "\\{[^\\}]*\\}",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.logging/share/classes/sun/net/www/protocol/http/logging/HttpLogFormatter.java",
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
        index: 4307usize,
        id: "6039f32be42b2fef",
        pattern: "<[^>]*>",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/log/LogLevel.java",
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
        index: 7412usize,
        id: "60ee4753d0cc6cee",
        pattern: "\\[[^]]*]",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/metrics/AbstractClassCouplingCheck.java",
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
        index: 76usize,
        id: "72ee6c1f9bb714e4",
        pattern: "\n\\s*\\*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/java/java-impl/src/com/intellij/codeInspection/javaDoc/JavadocLinkAsPlainTextInspection.java",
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
        index: 4858usize,
        id: "bebe7bcb056d372c",
        pattern: "GNU LESSER GENERAL PUBLIC LICENSE.*Version 3",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/build-tools-internal/src/main/java/org/elasticsearch/gradle/internal/precommit/LicenseAnalyzer.java",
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
        index: 6564usize,
        id: "99fff47fb8b0049f",
        pattern: "\\*\\*\\*\\s*failed to import\\s+extension\\s+([a-zA-z0-9\\.-]+).*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/hg4idea/src/org/zmlx/hg4idea/util/HgVersion.java",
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
    support::Entry {
        local: 22usize,
        index: 4623usize,
        id: "ec4775e3ad98b410",
        pattern: "Apache.*License.*[vV]ersion.*2\\.0",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/build-tools-internal/src/main/java/org/elasticsearch/gradle/internal/precommit/LicenseAnalyzer.java",
        dialect: "java",
        native: Some(native_count_22),
        rust: Some(rust_count_22),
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
        local: 23usize,
        index: 5002usize,
        id: "dbc7e4bb7d9b9f17",
        pattern: "Mozilla\\s*Public\\s*License\\s*Version\\s*2\\.0",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/build-tools-internal/src/main/java/org/elasticsearch/gradle/internal/precommit/LicenseAnalyzer.java",
        dialect: "java",
        native: Some(native_count_23),
        rust: Some(rust_count_23),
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
        local: 24usize,
        index: 6514usize,
        id: "2410bf57b01e1968",
        pattern: "\\(R\\)eject.*\\?\\s?",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/svn4idea/src/org/jetbrains/idea/svn/commandLine/TerminalSslCertificateModule.java",
        dialect: "java",
        native: Some(native_count_24),
        rust: Some(rust_count_24),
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
        local: 25usize,
        index: 3700usize,
        id: "b2e528314764227a",
        pattern: "227 .* \\(?(\\d{1,3},\\d{1,3},\\d{1,3},\\d{1,3}),(\\d{1,3}),(\\d{1,3})\\)?",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.base/share/classes/sun/net/ftp/impl/FtpClient.java",
        dialect: "java",
        native: Some(native_count_25),
        rust: Some(rust_count_25),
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
        local: 26usize,
        index: 8527usize,
        id: "20bbd0427ea9ce25",
        pattern: "\\{\\{[^{}]*}[^}]",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/misc/theme-verifier/src/main/java/org/keycloak/themeverifier/VerifyMessageProperties.java",
        dialect: "java",
        native: Some(native_count_26),
        rust: Some(rust_count_26),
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
        local: 27usize,
        index: 4743usize,
        id: "5a75b33aac8ad582",
        pattern: "COMMON DEVELOPMENT AND DISTRIBUTION LICENSE.*Version 1.0",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/build-tools-internal/src/main/java/org/elasticsearch/gradle/internal/precommit/LicenseAnalyzer.java",
        dialect: "java",
        native: Some(native_count_27),
        rust: Some(rust_count_27),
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
        local: 28usize,
        index: 4744usize,
        id: "5a75b43aac8ad735",
        pattern: "COMMON DEVELOPMENT AND DISTRIBUTION LICENSE.*Version 1.1",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/build-tools-internal/src/main/java/org/elasticsearch/gradle/internal/precommit/LicenseAnalyzer.java",
        dialect: "java",
        native: Some(native_count_28),
        rust: Some(rust_count_28),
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
        local: 29usize,
        index: 4987usize,
        id: "900b0e77fa62fc3b",
        pattern: "Mozilla Public License.*Version 1.1",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/build-tools-internal/src/main/java/org/elasticsearch/gradle/internal/precommit/LicenseAnalyzer.java",
        dialect: "java",
        native: Some(native_count_29),
        rust: Some(rust_count_29),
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
        local: 30usize,
        index: 4857usize,
        id: "9e43422e29de2176",
        pattern: "GNU LESSER GENERAL PUBLIC LICENSE.*Version 2.1",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/build-tools-internal/src/main/java/org/elasticsearch/gradle/internal/precommit/LicenseAnalyzer.java",
        dialect: "java",
        native: Some(native_count_30),
        rust: Some(rust_count_30),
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
        local: 31usize,
        index: 5132usize,
        id: "d949d518a21d147d",
        pattern: "SHOT *\\(private.*\\)",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/model/UpdateSite.java",
        dialect: "java",
        native: Some(native_count_31),
        rust: Some(rust_count_31),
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
    fn setup_native_daa61ae9b0618980(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DAA61AE9B0618980,
        GROUP_NAME,
        "count_java_n_s_n_s_daa61ae9b0618980"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_daa61ae9b0618980)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_daa61ae9b0618980)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_daa61ae9b0618980)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_daa61ae9b0618980)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_daa61ae9b0618980)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_daa61ae9b0618980)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_daa61ae9b0618980)]
    #[bench::zero_run(args = (7usize), setup = setup_native_daa61ae9b0618980)]
    #[bench::space_run(args = (8usize), setup = setup_native_daa61ae9b0618980)]
    #[bench::newline_run(args = (9usize), setup = setup_native_daa61ae9b0618980)]
    #[bench::alternating(args = (10usize), setup = setup_native_daa61ae9b0618980)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_daa61ae9b0618980)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_daa61ae9b0618980)]
    fn native_daa61ae9b0618980(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_daa61ae9b0618980"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_daa61ae9b0618980(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DAA61AE9B0618980,
        GROUP_NAME,
        "count_rust_n_s_n_s_daa61ae9b0618980"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_daa61ae9b0618980)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_daa61ae9b0618980)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_daa61ae9b0618980)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_daa61ae9b0618980)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_daa61ae9b0618980)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_daa61ae9b0618980)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_daa61ae9b0618980)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_daa61ae9b0618980)]
    #[bench::space_run(args = (8usize), setup = setup_rust_daa61ae9b0618980)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_daa61ae9b0618980)]
    #[bench::alternating(args = (10usize), setup = setup_rust_daa61ae9b0618980)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_daa61ae9b0618980)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_daa61ae9b0618980)]
    fn rust_daa61ae9b0618980(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_daa61ae9b0618980"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_daa61ae9b0618980(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DAA61AE9B0618980,
        GROUP_NAME,
        "count_rust_n_s_n_s_daa61ae9b0618980"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_daa61ae9b0618980)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_daa61ae9b0618980)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_daa61ae9b0618980)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_daa61ae9b0618980)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_daa61ae9b0618980)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_daa61ae9b0618980)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_daa61ae9b0618980)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_daa61ae9b0618980)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_daa61ae9b0618980)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_daa61ae9b0618980)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_daa61ae9b0618980)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_daa61ae9b0618980)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_daa61ae9b0618980)]
    fn reference_daa61ae9b0618980(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_daa61ae9b0618980"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a48af41217f1bb1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A48AF41217F1BB1,
        GROUP_NAME,
        "count_java_iframe_0_9_a_7a48af41217f1bb1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a48af41217f1bb1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a48af41217f1bb1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a48af41217f1bb1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a48af41217f1bb1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a48af41217f1bb1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a48af41217f1bb1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a48af41217f1bb1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a48af41217f1bb1)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a48af41217f1bb1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a48af41217f1bb1)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a48af41217f1bb1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a48af41217f1bb1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a48af41217f1bb1)]
    fn native_7a48af41217f1bb1(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a48af41217f1bb1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a48af41217f1bb1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A48AF41217F1BB1,
        GROUP_NAME,
        "count_rust_iframe_0_9_a_7a48af41217f1bb1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a48af41217f1bb1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a48af41217f1bb1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a48af41217f1bb1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a48af41217f1bb1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a48af41217f1bb1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a48af41217f1bb1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a48af41217f1bb1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a48af41217f1bb1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a48af41217f1bb1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a48af41217f1bb1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a48af41217f1bb1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a48af41217f1bb1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a48af41217f1bb1)]
    fn rust_7a48af41217f1bb1(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a48af41217f1bb1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a48af41217f1bb1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A48AF41217F1BB1,
        GROUP_NAME,
        "count_rust_iframe_0_9_a_7a48af41217f1bb1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a48af41217f1bb1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a48af41217f1bb1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a48af41217f1bb1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a48af41217f1bb1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a48af41217f1bb1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a48af41217f1bb1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a48af41217f1bb1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a48af41217f1bb1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a48af41217f1bb1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a48af41217f1bb1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a48af41217f1bb1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a48af41217f1bb1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a48af41217f1bb1)]
    fn reference_7a48af41217f1bb1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a48af41217f1bb1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e5d567223086a0a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E5D567223086A0A1,
        GROUP_NAME,
        "count_java_noinspection_e5d567223086a0a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e5d567223086a0a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e5d567223086a0a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e5d567223086a0a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e5d567223086a0a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e5d567223086a0a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e5d567223086a0a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e5d567223086a0a1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e5d567223086a0a1)]
    #[bench::space_run(args = (8usize), setup = setup_native_e5d567223086a0a1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e5d567223086a0a1)]
    #[bench::alternating(args = (10usize), setup = setup_native_e5d567223086a0a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e5d567223086a0a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e5d567223086a0a1)]
    fn native_e5d567223086a0a1(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e5d567223086a0a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e5d567223086a0a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E5D567223086A0A1,
        GROUP_NAME,
        "count_rust_noinspection_e5d567223086a0a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e5d567223086a0a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e5d567223086a0a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e5d567223086a0a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e5d567223086a0a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e5d567223086a0a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e5d567223086a0a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e5d567223086a0a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e5d567223086a0a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e5d567223086a0a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e5d567223086a0a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e5d567223086a0a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e5d567223086a0a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e5d567223086a0a1)]
    fn rust_e5d567223086a0a1(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e5d567223086a0a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e5d567223086a0a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E5D567223086A0A1,
        GROUP_NAME,
        "count_rust_noinspection_e5d567223086a0a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e5d567223086a0a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e5d567223086a0a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e5d567223086a0a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e5d567223086a0a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e5d567223086a0a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e5d567223086a0a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e5d567223086a0a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e5d567223086a0a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e5d567223086a0a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e5d567223086a0a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e5d567223086a0a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e5d567223086a0a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e5d567223086a0a1)]
    fn reference_e5d567223086a0a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e5d567223086a0a1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ade73f9f6568f738(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ADE73F9F6568F738,
        GROUP_NAME,
        "count_java_s_w_s_s_ade73f9f6568f738"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ade73f9f6568f738)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ade73f9f6568f738)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ade73f9f6568f738)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ade73f9f6568f738)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ade73f9f6568f738)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ade73f9f6568f738)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ade73f9f6568f738)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ade73f9f6568f738)]
    #[bench::space_run(args = (8usize), setup = setup_native_ade73f9f6568f738)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ade73f9f6568f738)]
    #[bench::alternating(args = (10usize), setup = setup_native_ade73f9f6568f738)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ade73f9f6568f738)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ade73f9f6568f738)]
    fn native_ade73f9f6568f738(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ade73f9f6568f738"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ade73f9f6568f738(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ADE73F9F6568F738,
        GROUP_NAME,
        "count_rust_s_w_s_s_ade73f9f6568f738"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ade73f9f6568f738)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ade73f9f6568f738)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ade73f9f6568f738)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ade73f9f6568f738)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ade73f9f6568f738)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ade73f9f6568f738)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ade73f9f6568f738)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ade73f9f6568f738)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ade73f9f6568f738)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ade73f9f6568f738)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ade73f9f6568f738)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ade73f9f6568f738)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ade73f9f6568f738)]
    fn rust_ade73f9f6568f738(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ade73f9f6568f738"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ade73f9f6568f738(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ADE73F9F6568F738,
        GROUP_NAME,
        "count_rust_s_w_s_s_ade73f9f6568f738"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ade73f9f6568f738)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ade73f9f6568f738)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ade73f9f6568f738)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ade73f9f6568f738)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ade73f9f6568f738)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ade73f9f6568f738)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ade73f9f6568f738)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ade73f9f6568f738)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ade73f9f6568f738)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ade73f9f6568f738)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ade73f9f6568f738)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ade73f9f6568f738)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ade73f9f6568f738)]
    fn reference_ade73f9f6568f738(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ade73f9f6568f738"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4f7d703129f496c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4F7D703129F496C8,
        GROUP_NAME,
        "count_java_next_4f7d703129f496c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4f7d703129f496c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4f7d703129f496c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4f7d703129f496c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4f7d703129f496c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4f7d703129f496c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4f7d703129f496c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4f7d703129f496c8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4f7d703129f496c8)]
    #[bench::space_run(args = (8usize), setup = setup_native_4f7d703129f496c8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4f7d703129f496c8)]
    #[bench::alternating(args = (10usize), setup = setup_native_4f7d703129f496c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4f7d703129f496c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4f7d703129f496c8)]
    fn native_4f7d703129f496c8(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4f7d703129f496c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4f7d703129f496c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4F7D703129F496C8, GROUP_NAME, "count_rust_next_4f7d703129f496c8")]
    #[bench::empty(args = (0usize), setup = setup_rust_4f7d703129f496c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4f7d703129f496c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4f7d703129f496c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4f7d703129f496c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4f7d703129f496c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4f7d703129f496c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4f7d703129f496c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4f7d703129f496c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4f7d703129f496c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4f7d703129f496c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4f7d703129f496c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4f7d703129f496c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4f7d703129f496c8)]
    fn rust_4f7d703129f496c8(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4f7d703129f496c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4f7d703129f496c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4F7D703129F496C8,
        GROUP_NAME,
        "count_rust_next_4f7d703129f496c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4f7d703129f496c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4f7d703129f496c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4f7d703129f496c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4f7d703129f496c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4f7d703129f496c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4f7d703129f496c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4f7d703129f496c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4f7d703129f496c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4f7d703129f496c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4f7d703129f496c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4f7d703129f496c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4f7d703129f496c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4f7d703129f496c8)]
    fn reference_4f7d703129f496c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4f7d703129f496c8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_adc4dfa2f5de3877(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_ADC4DFA2F5DE3877, GROUP_NAME, "count_java_s_adc4dfa2f5de3877")]
    #[bench::empty(args = (0usize), setup = setup_native_adc4dfa2f5de3877)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_adc4dfa2f5de3877)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_adc4dfa2f5de3877)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_adc4dfa2f5de3877)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_adc4dfa2f5de3877)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_adc4dfa2f5de3877)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_adc4dfa2f5de3877)]
    #[bench::zero_run(args = (7usize), setup = setup_native_adc4dfa2f5de3877)]
    #[bench::space_run(args = (8usize), setup = setup_native_adc4dfa2f5de3877)]
    #[bench::newline_run(args = (9usize), setup = setup_native_adc4dfa2f5de3877)]
    #[bench::alternating(args = (10usize), setup = setup_native_adc4dfa2f5de3877)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_adc4dfa2f5de3877)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_adc4dfa2f5de3877)]
    fn native_adc4dfa2f5de3877(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_adc4dfa2f5de3877"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_adc4dfa2f5de3877(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_ADC4DFA2F5DE3877, GROUP_NAME, "count_rust_s_adc4dfa2f5de3877")]
    #[bench::empty(args = (0usize), setup = setup_rust_adc4dfa2f5de3877)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_adc4dfa2f5de3877)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_adc4dfa2f5de3877)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_adc4dfa2f5de3877)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_adc4dfa2f5de3877)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_adc4dfa2f5de3877)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_adc4dfa2f5de3877)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_adc4dfa2f5de3877)]
    #[bench::space_run(args = (8usize), setup = setup_rust_adc4dfa2f5de3877)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_adc4dfa2f5de3877)]
    #[bench::alternating(args = (10usize), setup = setup_rust_adc4dfa2f5de3877)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_adc4dfa2f5de3877)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_adc4dfa2f5de3877)]
    fn rust_adc4dfa2f5de3877(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_adc4dfa2f5de3877"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_adc4dfa2f5de3877(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ADC4DFA2F5DE3877,
        GROUP_NAME,
        "count_rust_s_adc4dfa2f5de3877"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_adc4dfa2f5de3877)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_adc4dfa2f5de3877)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_adc4dfa2f5de3877)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_adc4dfa2f5de3877)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_adc4dfa2f5de3877)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_adc4dfa2f5de3877)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_adc4dfa2f5de3877)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_adc4dfa2f5de3877)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_adc4dfa2f5de3877)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_adc4dfa2f5de3877)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_adc4dfa2f5de3877)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_adc4dfa2f5de3877)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_adc4dfa2f5de3877)]
    fn reference_adc4dfa2f5de3877(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_adc4dfa2f5de3877"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b065f2c373efff9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B065F2C373EFFF9F,
        GROUP_NAME,
        "count_java_ml_get_b065f2c373efff9f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b065f2c373efff9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b065f2c373efff9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b065f2c373efff9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b065f2c373efff9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b065f2c373efff9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b065f2c373efff9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b065f2c373efff9f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b065f2c373efff9f)]
    #[bench::space_run(args = (8usize), setup = setup_native_b065f2c373efff9f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b065f2c373efff9f)]
    #[bench::alternating(args = (10usize), setup = setup_native_b065f2c373efff9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b065f2c373efff9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b065f2c373efff9f)]
    fn native_b065f2c373efff9f(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b065f2c373efff9f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b065f2c373efff9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B065F2C373EFFF9F,
        GROUP_NAME,
        "count_rust_ml_get_b065f2c373efff9f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b065f2c373efff9f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b065f2c373efff9f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b065f2c373efff9f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b065f2c373efff9f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b065f2c373efff9f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b065f2c373efff9f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b065f2c373efff9f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b065f2c373efff9f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b065f2c373efff9f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b065f2c373efff9f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b065f2c373efff9f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b065f2c373efff9f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b065f2c373efff9f)]
    fn rust_b065f2c373efff9f(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b065f2c373efff9f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b065f2c373efff9f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B065F2C373EFFF9F,
        GROUP_NAME,
        "count_rust_ml_get_b065f2c373efff9f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b065f2c373efff9f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b065f2c373efff9f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b065f2c373efff9f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b065f2c373efff9f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b065f2c373efff9f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b065f2c373efff9f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b065f2c373efff9f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b065f2c373efff9f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b065f2c373efff9f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b065f2c373efff9f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b065f2c373efff9f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b065f2c373efff9f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b065f2c373efff9f)]
    fn reference_b065f2c373efff9f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b065f2c373efff9f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b3d994eef399d04e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B3D994EEF399D04E,
        GROUP_NAME,
        "count_java_http_b3d994eef399d04e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b3d994eef399d04e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b3d994eef399d04e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b3d994eef399d04e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b3d994eef399d04e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b3d994eef399d04e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b3d994eef399d04e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b3d994eef399d04e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b3d994eef399d04e)]
    #[bench::space_run(args = (8usize), setup = setup_native_b3d994eef399d04e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b3d994eef399d04e)]
    #[bench::alternating(args = (10usize), setup = setup_native_b3d994eef399d04e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b3d994eef399d04e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b3d994eef399d04e)]
    fn native_b3d994eef399d04e(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b3d994eef399d04e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b3d994eef399d04e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B3D994EEF399D04E, GROUP_NAME, "count_rust_http_b3d994eef399d04e")]
    #[bench::empty(args = (0usize), setup = setup_rust_b3d994eef399d04e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b3d994eef399d04e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b3d994eef399d04e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b3d994eef399d04e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b3d994eef399d04e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b3d994eef399d04e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b3d994eef399d04e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b3d994eef399d04e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b3d994eef399d04e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b3d994eef399d04e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b3d994eef399d04e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b3d994eef399d04e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b3d994eef399d04e)]
    fn rust_b3d994eef399d04e(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b3d994eef399d04e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b3d994eef399d04e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B3D994EEF399D04E,
        GROUP_NAME,
        "count_rust_http_b3d994eef399d04e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b3d994eef399d04e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b3d994eef399d04e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b3d994eef399d04e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b3d994eef399d04e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b3d994eef399d04e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b3d994eef399d04e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b3d994eef399d04e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b3d994eef399d04e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b3d994eef399d04e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b3d994eef399d04e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b3d994eef399d04e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b3d994eef399d04e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b3d994eef399d04e)]
    fn reference_b3d994eef399d04e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b3d994eef399d04e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b84efba7026defc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_B84EFBA7026DEFC4, GROUP_NAME, "count_java_val_b84efba7026defc4")]
    #[bench::empty(args = (0usize), setup = setup_native_b84efba7026defc4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b84efba7026defc4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b84efba7026defc4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b84efba7026defc4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b84efba7026defc4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b84efba7026defc4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b84efba7026defc4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b84efba7026defc4)]
    #[bench::space_run(args = (8usize), setup = setup_native_b84efba7026defc4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b84efba7026defc4)]
    #[bench::alternating(args = (10usize), setup = setup_native_b84efba7026defc4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b84efba7026defc4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b84efba7026defc4)]
    fn native_b84efba7026defc4(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b84efba7026defc4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b84efba7026defc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B84EFBA7026DEFC4, GROUP_NAME, "count_rust_val_b84efba7026defc4")]
    #[bench::empty(args = (0usize), setup = setup_rust_b84efba7026defc4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b84efba7026defc4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b84efba7026defc4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b84efba7026defc4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b84efba7026defc4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b84efba7026defc4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b84efba7026defc4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b84efba7026defc4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b84efba7026defc4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b84efba7026defc4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b84efba7026defc4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b84efba7026defc4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b84efba7026defc4)]
    fn rust_b84efba7026defc4(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b84efba7026defc4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b84efba7026defc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B84EFBA7026DEFC4,
        GROUP_NAME,
        "count_rust_val_b84efba7026defc4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b84efba7026defc4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b84efba7026defc4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b84efba7026defc4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b84efba7026defc4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b84efba7026defc4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b84efba7026defc4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b84efba7026defc4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b84efba7026defc4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b84efba7026defc4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b84efba7026defc4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b84efba7026defc4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b84efba7026defc4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b84efba7026defc4)]
    fn reference_b84efba7026defc4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b84efba7026defc4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f3eda52fe81f3e89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F3EDA52FE81F3E89,
        GROUP_NAME,
        "count_java_hadoop_client_api_f3eda52fe81f3e89"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f3eda52fe81f3e89)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f3eda52fe81f3e89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f3eda52fe81f3e89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f3eda52fe81f3e89)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f3eda52fe81f3e89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f3eda52fe81f3e89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f3eda52fe81f3e89)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f3eda52fe81f3e89)]
    #[bench::space_run(args = (8usize), setup = setup_native_f3eda52fe81f3e89)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f3eda52fe81f3e89)]
    #[bench::alternating(args = (10usize), setup = setup_native_f3eda52fe81f3e89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f3eda52fe81f3e89)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f3eda52fe81f3e89)]
    fn native_f3eda52fe81f3e89(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f3eda52fe81f3e89"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f3eda52fe81f3e89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F3EDA52FE81F3E89,
        GROUP_NAME,
        "count_rust_hadoop_client_api_f3eda52fe81f3e89"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f3eda52fe81f3e89)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f3eda52fe81f3e89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f3eda52fe81f3e89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f3eda52fe81f3e89)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f3eda52fe81f3e89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f3eda52fe81f3e89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f3eda52fe81f3e89)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f3eda52fe81f3e89)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f3eda52fe81f3e89)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f3eda52fe81f3e89)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f3eda52fe81f3e89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f3eda52fe81f3e89)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f3eda52fe81f3e89)]
    fn rust_f3eda52fe81f3e89(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f3eda52fe81f3e89"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3eda52fe81f3e89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3EDA52FE81F3E89,
        GROUP_NAME,
        "count_rust_hadoop_client_api_f3eda52fe81f3e89"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3eda52fe81f3e89)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3eda52fe81f3e89)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3eda52fe81f3e89)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3eda52fe81f3e89)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3eda52fe81f3e89)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3eda52fe81f3e89)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3eda52fe81f3e89)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3eda52fe81f3e89)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3eda52fe81f3e89)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3eda52fe81f3e89)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3eda52fe81f3e89)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3eda52fe81f3e89)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3eda52fe81f3e89)]
    fn reference_f3eda52fe81f3e89(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3eda52fe81f3e89"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a344d3113cada4e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_A344D3113CADA4E1, GROUP_NAME, "count_java_d_a344d3113cada4e1")]
    #[bench::empty(args = (0usize), setup = setup_native_a344d3113cada4e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a344d3113cada4e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a344d3113cada4e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a344d3113cada4e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a344d3113cada4e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a344d3113cada4e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a344d3113cada4e1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a344d3113cada4e1)]
    #[bench::space_run(args = (8usize), setup = setup_native_a344d3113cada4e1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a344d3113cada4e1)]
    #[bench::alternating(args = (10usize), setup = setup_native_a344d3113cada4e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a344d3113cada4e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a344d3113cada4e1)]
    fn native_a344d3113cada4e1(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a344d3113cada4e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a344d3113cada4e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A344D3113CADA4E1, GROUP_NAME, "count_rust_d_a344d3113cada4e1")]
    #[bench::empty(args = (0usize), setup = setup_rust_a344d3113cada4e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a344d3113cada4e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a344d3113cada4e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a344d3113cada4e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a344d3113cada4e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a344d3113cada4e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a344d3113cada4e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a344d3113cada4e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a344d3113cada4e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a344d3113cada4e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a344d3113cada4e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a344d3113cada4e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a344d3113cada4e1)]
    fn rust_a344d3113cada4e1(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a344d3113cada4e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a344d3113cada4e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A344D3113CADA4E1,
        GROUP_NAME,
        "count_rust_d_a344d3113cada4e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a344d3113cada4e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a344d3113cada4e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a344d3113cada4e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a344d3113cada4e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a344d3113cada4e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a344d3113cada4e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a344d3113cada4e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a344d3113cada4e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a344d3113cada4e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a344d3113cada4e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a344d3113cada4e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a344d3113cada4e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a344d3113cada4e1)]
    fn reference_a344d3113cada4e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a344d3113cada4e1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0ba03674cb3ecfed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0BA03674CB3ECFED,
        GROUP_NAME,
        "count_java_help_s_0ba03674cb3ecfed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0ba03674cb3ecfed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0ba03674cb3ecfed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0ba03674cb3ecfed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0ba03674cb3ecfed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0ba03674cb3ecfed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0ba03674cb3ecfed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0ba03674cb3ecfed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0ba03674cb3ecfed)]
    #[bench::space_run(args = (8usize), setup = setup_native_0ba03674cb3ecfed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0ba03674cb3ecfed)]
    #[bench::alternating(args = (10usize), setup = setup_native_0ba03674cb3ecfed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0ba03674cb3ecfed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0ba03674cb3ecfed)]
    fn native_0ba03674cb3ecfed(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0ba03674cb3ecfed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0ba03674cb3ecfed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0BA03674CB3ECFED,
        GROUP_NAME,
        "count_rust_help_s_0ba03674cb3ecfed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0ba03674cb3ecfed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0ba03674cb3ecfed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0ba03674cb3ecfed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0ba03674cb3ecfed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0ba03674cb3ecfed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0ba03674cb3ecfed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0ba03674cb3ecfed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0ba03674cb3ecfed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0ba03674cb3ecfed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0ba03674cb3ecfed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0ba03674cb3ecfed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0ba03674cb3ecfed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0ba03674cb3ecfed)]
    fn rust_0ba03674cb3ecfed(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0ba03674cb3ecfed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ba03674cb3ecfed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0BA03674CB3ECFED,
        GROUP_NAME,
        "count_rust_help_s_0ba03674cb3ecfed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ba03674cb3ecfed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ba03674cb3ecfed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ba03674cb3ecfed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ba03674cb3ecfed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ba03674cb3ecfed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ba03674cb3ecfed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ba03674cb3ecfed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ba03674cb3ecfed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ba03674cb3ecfed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ba03674cb3ecfed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ba03674cb3ecfed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ba03674cb3ecfed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ba03674cb3ecfed)]
    fn reference_0ba03674cb3ecfed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ba03674cb3ecfed"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b3529b5a01e6ea5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B3529B5A01E6EA5,
        GROUP_NAME,
        "count_java_clear_s_7b3529b5a01e6ea5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b3529b5a01e6ea5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b3529b5a01e6ea5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b3529b5a01e6ea5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b3529b5a01e6ea5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b3529b5a01e6ea5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b3529b5a01e6ea5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b3529b5a01e6ea5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b3529b5a01e6ea5)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b3529b5a01e6ea5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b3529b5a01e6ea5)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b3529b5a01e6ea5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b3529b5a01e6ea5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b3529b5a01e6ea5)]
    fn native_7b3529b5a01e6ea5(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b3529b5a01e6ea5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b3529b5a01e6ea5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B3529B5A01E6EA5,
        GROUP_NAME,
        "count_rust_clear_s_7b3529b5a01e6ea5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b3529b5a01e6ea5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b3529b5a01e6ea5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b3529b5a01e6ea5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b3529b5a01e6ea5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b3529b5a01e6ea5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b3529b5a01e6ea5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b3529b5a01e6ea5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b3529b5a01e6ea5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b3529b5a01e6ea5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b3529b5a01e6ea5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b3529b5a01e6ea5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b3529b5a01e6ea5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b3529b5a01e6ea5)]
    fn rust_7b3529b5a01e6ea5(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b3529b5a01e6ea5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b3529b5a01e6ea5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B3529B5A01E6EA5,
        GROUP_NAME,
        "count_rust_clear_s_7b3529b5a01e6ea5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b3529b5a01e6ea5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b3529b5a01e6ea5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b3529b5a01e6ea5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b3529b5a01e6ea5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b3529b5a01e6ea5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b3529b5a01e6ea5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b3529b5a01e6ea5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b3529b5a01e6ea5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b3529b5a01e6ea5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b3529b5a01e6ea5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b3529b5a01e6ea5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b3529b5a01e6ea5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b3529b5a01e6ea5)]
    fn reference_7b3529b5a01e6ea5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b3529b5a01e6ea5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_95568c5423f43d55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_95568C5423F43D55,
        GROUP_NAME,
        "count_java_150_opening_d_bytes_95568c5423f43d55"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_95568c5423f43d55)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_95568c5423f43d55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_95568c5423f43d55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_95568c5423f43d55)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_95568c5423f43d55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_95568c5423f43d55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_95568c5423f43d55)]
    #[bench::zero_run(args = (7usize), setup = setup_native_95568c5423f43d55)]
    #[bench::space_run(args = (8usize), setup = setup_native_95568c5423f43d55)]
    #[bench::newline_run(args = (9usize), setup = setup_native_95568c5423f43d55)]
    #[bench::alternating(args = (10usize), setup = setup_native_95568c5423f43d55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_95568c5423f43d55)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_95568c5423f43d55)]
    fn native_95568c5423f43d55(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_95568c5423f43d55"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_95568c5423f43d55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_95568C5423F43D55,
        GROUP_NAME,
        "count_rust_150_opening_d_bytes_95568c5423f43d55"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_95568c5423f43d55)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_95568c5423f43d55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_95568c5423f43d55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_95568c5423f43d55)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_95568c5423f43d55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_95568c5423f43d55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_95568c5423f43d55)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_95568c5423f43d55)]
    #[bench::space_run(args = (8usize), setup = setup_rust_95568c5423f43d55)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_95568c5423f43d55)]
    #[bench::alternating(args = (10usize), setup = setup_rust_95568c5423f43d55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_95568c5423f43d55)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_95568c5423f43d55)]
    fn rust_95568c5423f43d55(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_95568c5423f43d55"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95568c5423f43d55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95568C5423F43D55,
        GROUP_NAME,
        "count_rust_150_opening_d_bytes_95568c5423f43d55"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95568c5423f43d55)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95568c5423f43d55)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95568c5423f43d55)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95568c5423f43d55)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95568c5423f43d55)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95568c5423f43d55)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95568c5423f43d55)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95568c5423f43d55)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95568c5423f43d55)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95568c5423f43d55)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95568c5423f43d55)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95568c5423f43d55)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95568c5423f43d55)]
    fn reference_95568c5423f43d55(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95568c5423f43d55"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ee68fd49a4eea12d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EE68FD49A4EEA12D,
        GROUP_NAME,
        "count_java_listener_name_ee68fd49a4eea12d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ee68fd49a4eea12d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ee68fd49a4eea12d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ee68fd49a4eea12d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ee68fd49a4eea12d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ee68fd49a4eea12d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ee68fd49a4eea12d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ee68fd49a4eea12d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ee68fd49a4eea12d)]
    #[bench::space_run(args = (8usize), setup = setup_native_ee68fd49a4eea12d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ee68fd49a4eea12d)]
    #[bench::alternating(args = (10usize), setup = setup_native_ee68fd49a4eea12d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ee68fd49a4eea12d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ee68fd49a4eea12d)]
    fn native_ee68fd49a4eea12d(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ee68fd49a4eea12d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee68fd49a4eea12d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE68FD49A4EEA12D,
        GROUP_NAME,
        "count_rust_listener_name_ee68fd49a4eea12d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee68fd49a4eea12d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee68fd49a4eea12d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee68fd49a4eea12d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee68fd49a4eea12d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee68fd49a4eea12d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee68fd49a4eea12d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee68fd49a4eea12d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee68fd49a4eea12d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee68fd49a4eea12d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee68fd49a4eea12d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee68fd49a4eea12d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee68fd49a4eea12d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee68fd49a4eea12d)]
    fn rust_ee68fd49a4eea12d(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee68fd49a4eea12d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee68fd49a4eea12d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE68FD49A4EEA12D,
        GROUP_NAME,
        "count_rust_listener_name_ee68fd49a4eea12d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee68fd49a4eea12d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee68fd49a4eea12d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee68fd49a4eea12d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee68fd49a4eea12d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee68fd49a4eea12d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee68fd49a4eea12d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee68fd49a4eea12d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee68fd49a4eea12d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee68fd49a4eea12d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee68fd49a4eea12d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee68fd49a4eea12d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee68fd49a4eea12d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee68fd49a4eea12d)]
    fn reference_ee68fd49a4eea12d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee68fd49a4eea12d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18685f8334c02155(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_18685F8334C02155,
        GROUP_NAME,
        "count_rust_pattern_18685f8334c02155"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_18685f8334c02155)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18685f8334c02155)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18685f8334c02155)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18685f8334c02155)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18685f8334c02155)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18685f8334c02155)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18685f8334c02155)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18685f8334c02155)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18685f8334c02155)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18685f8334c02155)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18685f8334c02155)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18685f8334c02155)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18685f8334c02155)]
    fn rust_18685f8334c02155(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18685f8334c02155"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18685f8334c02155(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18685F8334C02155,
        GROUP_NAME,
        "count_rust_pattern_18685f8334c02155"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18685f8334c02155)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18685f8334c02155)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18685f8334c02155)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18685f8334c02155)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18685f8334c02155)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18685f8334c02155)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18685f8334c02155)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18685f8334c02155)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18685f8334c02155)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18685f8334c02155)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18685f8334c02155)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18685f8334c02155)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18685f8334c02155)]
    fn reference_18685f8334c02155(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18685f8334c02155"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2412eab49db16caa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2412EAB49DB16CAA,
        GROUP_NAME,
        "count_rust_pattern_2412eab49db16caa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2412eab49db16caa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2412eab49db16caa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2412eab49db16caa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2412eab49db16caa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2412eab49db16caa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2412eab49db16caa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2412eab49db16caa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2412eab49db16caa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2412eab49db16caa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2412eab49db16caa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2412eab49db16caa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2412eab49db16caa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2412eab49db16caa)]
    fn rust_2412eab49db16caa(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2412eab49db16caa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2412eab49db16caa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2412EAB49DB16CAA,
        GROUP_NAME,
        "count_rust_pattern_2412eab49db16caa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2412eab49db16caa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2412eab49db16caa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2412eab49db16caa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2412eab49db16caa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2412eab49db16caa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2412eab49db16caa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2412eab49db16caa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2412eab49db16caa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2412eab49db16caa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2412eab49db16caa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2412eab49db16caa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2412eab49db16caa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2412eab49db16caa)]
    fn reference_2412eab49db16caa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2412eab49db16caa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6039f32be42b2fef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6039F32BE42B2FEF,
        GROUP_NAME,
        "count_rust_pattern_6039f32be42b2fef"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6039f32be42b2fef)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6039f32be42b2fef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6039f32be42b2fef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6039f32be42b2fef)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6039f32be42b2fef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6039f32be42b2fef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6039f32be42b2fef)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6039f32be42b2fef)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6039f32be42b2fef)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6039f32be42b2fef)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6039f32be42b2fef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6039f32be42b2fef)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6039f32be42b2fef)]
    fn rust_6039f32be42b2fef(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6039f32be42b2fef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6039f32be42b2fef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6039F32BE42B2FEF,
        GROUP_NAME,
        "count_rust_pattern_6039f32be42b2fef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6039f32be42b2fef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6039f32be42b2fef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6039f32be42b2fef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6039f32be42b2fef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6039f32be42b2fef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6039f32be42b2fef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6039f32be42b2fef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6039f32be42b2fef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6039f32be42b2fef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6039f32be42b2fef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6039f32be42b2fef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6039f32be42b2fef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6039f32be42b2fef)]
    fn reference_6039f32be42b2fef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6039f32be42b2fef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_60ee4753d0cc6cee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_60EE4753D0CC6CEE,
        GROUP_NAME,
        "count_rust_pattern_60ee4753d0cc6cee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_60ee4753d0cc6cee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_60ee4753d0cc6cee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_60ee4753d0cc6cee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_60ee4753d0cc6cee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_60ee4753d0cc6cee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_60ee4753d0cc6cee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_60ee4753d0cc6cee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_60ee4753d0cc6cee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_60ee4753d0cc6cee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_60ee4753d0cc6cee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_60ee4753d0cc6cee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_60ee4753d0cc6cee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_60ee4753d0cc6cee)]
    fn rust_60ee4753d0cc6cee(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_60ee4753d0cc6cee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_60ee4753d0cc6cee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_60EE4753D0CC6CEE,
        GROUP_NAME,
        "count_rust_pattern_60ee4753d0cc6cee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_60ee4753d0cc6cee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_60ee4753d0cc6cee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_60ee4753d0cc6cee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_60ee4753d0cc6cee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_60ee4753d0cc6cee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_60ee4753d0cc6cee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_60ee4753d0cc6cee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_60ee4753d0cc6cee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_60ee4753d0cc6cee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_60ee4753d0cc6cee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_60ee4753d0cc6cee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_60ee4753d0cc6cee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_60ee4753d0cc6cee)]
    fn reference_60ee4753d0cc6cee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_60ee4753d0cc6cee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_72ee6c1f9bb714e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_72EE6C1F9BB714E4, GROUP_NAME, "count_java_s_72ee6c1f9bb714e4")]
    #[bench::empty(args = (0usize), setup = setup_native_72ee6c1f9bb714e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_72ee6c1f9bb714e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_72ee6c1f9bb714e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_72ee6c1f9bb714e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_72ee6c1f9bb714e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_72ee6c1f9bb714e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_72ee6c1f9bb714e4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_72ee6c1f9bb714e4)]
    #[bench::space_run(args = (8usize), setup = setup_native_72ee6c1f9bb714e4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_72ee6c1f9bb714e4)]
    #[bench::alternating(args = (10usize), setup = setup_native_72ee6c1f9bb714e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_72ee6c1f9bb714e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_72ee6c1f9bb714e4)]
    fn native_72ee6c1f9bb714e4(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_72ee6c1f9bb714e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_72ee6c1f9bb714e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_72EE6C1F9BB714E4, GROUP_NAME, "count_rust_s_72ee6c1f9bb714e4")]
    #[bench::empty(args = (0usize), setup = setup_rust_72ee6c1f9bb714e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_72ee6c1f9bb714e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_72ee6c1f9bb714e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_72ee6c1f9bb714e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_72ee6c1f9bb714e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_72ee6c1f9bb714e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_72ee6c1f9bb714e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_72ee6c1f9bb714e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_72ee6c1f9bb714e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_72ee6c1f9bb714e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_72ee6c1f9bb714e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_72ee6c1f9bb714e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_72ee6c1f9bb714e4)]
    fn rust_72ee6c1f9bb714e4(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_72ee6c1f9bb714e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72ee6c1f9bb714e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72EE6C1F9BB714E4,
        GROUP_NAME,
        "count_rust_s_72ee6c1f9bb714e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72ee6c1f9bb714e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72ee6c1f9bb714e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72ee6c1f9bb714e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72ee6c1f9bb714e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72ee6c1f9bb714e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72ee6c1f9bb714e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72ee6c1f9bb714e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72ee6c1f9bb714e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72ee6c1f9bb714e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72ee6c1f9bb714e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72ee6c1f9bb714e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72ee6c1f9bb714e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72ee6c1f9bb714e4)]
    fn reference_72ee6c1f9bb714e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72ee6c1f9bb714e4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bebe7bcb056d372c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BEBE7BCB056D372C,
        GROUP_NAME,
        "count_java_gnu_lesser_general_public_bebe7bcb056d372c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bebe7bcb056d372c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bebe7bcb056d372c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bebe7bcb056d372c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bebe7bcb056d372c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bebe7bcb056d372c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bebe7bcb056d372c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bebe7bcb056d372c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bebe7bcb056d372c)]
    #[bench::space_run(args = (8usize), setup = setup_native_bebe7bcb056d372c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bebe7bcb056d372c)]
    #[bench::alternating(args = (10usize), setup = setup_native_bebe7bcb056d372c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bebe7bcb056d372c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bebe7bcb056d372c)]
    fn native_bebe7bcb056d372c(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bebe7bcb056d372c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bebe7bcb056d372c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BEBE7BCB056D372C,
        GROUP_NAME,
        "count_rust_gnu_lesser_general_public_bebe7bcb056d372c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bebe7bcb056d372c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bebe7bcb056d372c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bebe7bcb056d372c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bebe7bcb056d372c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bebe7bcb056d372c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bebe7bcb056d372c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bebe7bcb056d372c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bebe7bcb056d372c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bebe7bcb056d372c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bebe7bcb056d372c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bebe7bcb056d372c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bebe7bcb056d372c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bebe7bcb056d372c)]
    fn rust_bebe7bcb056d372c(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bebe7bcb056d372c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bebe7bcb056d372c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BEBE7BCB056D372C,
        GROUP_NAME,
        "count_rust_gnu_lesser_general_public_bebe7bcb056d372c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bebe7bcb056d372c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bebe7bcb056d372c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bebe7bcb056d372c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bebe7bcb056d372c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bebe7bcb056d372c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bebe7bcb056d372c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bebe7bcb056d372c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bebe7bcb056d372c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bebe7bcb056d372c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bebe7bcb056d372c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bebe7bcb056d372c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bebe7bcb056d372c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bebe7bcb056d372c)]
    fn reference_bebe7bcb056d372c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bebe7bcb056d372c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_99fff47fb8b0049f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_99FFF47FB8B0049F,
        GROUP_NAME,
        "count_java_s_failed_to_import_99fff47fb8b0049f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_99fff47fb8b0049f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_99fff47fb8b0049f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_99fff47fb8b0049f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_99fff47fb8b0049f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_99fff47fb8b0049f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_99fff47fb8b0049f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_99fff47fb8b0049f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_99fff47fb8b0049f)]
    #[bench::space_run(args = (8usize), setup = setup_native_99fff47fb8b0049f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_99fff47fb8b0049f)]
    #[bench::alternating(args = (10usize), setup = setup_native_99fff47fb8b0049f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_99fff47fb8b0049f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_99fff47fb8b0049f)]
    fn native_99fff47fb8b0049f(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_99fff47fb8b0049f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99fff47fb8b0049f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_99FFF47FB8B0049F,
        GROUP_NAME,
        "count_rust_s_failed_to_import_99fff47fb8b0049f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_99fff47fb8b0049f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99fff47fb8b0049f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99fff47fb8b0049f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99fff47fb8b0049f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99fff47fb8b0049f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99fff47fb8b0049f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99fff47fb8b0049f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99fff47fb8b0049f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99fff47fb8b0049f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99fff47fb8b0049f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99fff47fb8b0049f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99fff47fb8b0049f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99fff47fb8b0049f)]
    fn rust_99fff47fb8b0049f(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99fff47fb8b0049f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99fff47fb8b0049f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99FFF47FB8B0049F,
        GROUP_NAME,
        "count_rust_s_failed_to_import_99fff47fb8b0049f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99fff47fb8b0049f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99fff47fb8b0049f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99fff47fb8b0049f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99fff47fb8b0049f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99fff47fb8b0049f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99fff47fb8b0049f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99fff47fb8b0049f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99fff47fb8b0049f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99fff47fb8b0049f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99fff47fb8b0049f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99fff47fb8b0049f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99fff47fb8b0049f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99fff47fb8b0049f)]
    fn reference_99fff47fb8b0049f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99fff47fb8b0049f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec4775e3ad98b410(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EC4775E3AD98B410,
        GROUP_NAME,
        "count_java_apache_license_vv_ersion_ec4775e3ad98b410"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ec4775e3ad98b410)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec4775e3ad98b410)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec4775e3ad98b410)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec4775e3ad98b410)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec4775e3ad98b410)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec4775e3ad98b410)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec4775e3ad98b410)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec4775e3ad98b410)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec4775e3ad98b410)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec4775e3ad98b410)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec4775e3ad98b410)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec4775e3ad98b410)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec4775e3ad98b410)]
    fn native_ec4775e3ad98b410(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec4775e3ad98b410"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec4775e3ad98b410(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC4775E3AD98B410,
        GROUP_NAME,
        "count_rust_apache_license_vv_ersion_ec4775e3ad98b410"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec4775e3ad98b410)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec4775e3ad98b410)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec4775e3ad98b410)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec4775e3ad98b410)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec4775e3ad98b410)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec4775e3ad98b410)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec4775e3ad98b410)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec4775e3ad98b410)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec4775e3ad98b410)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec4775e3ad98b410)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec4775e3ad98b410)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec4775e3ad98b410)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec4775e3ad98b410)]
    fn rust_ec4775e3ad98b410(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec4775e3ad98b410"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec4775e3ad98b410(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC4775E3AD98B410,
        GROUP_NAME,
        "count_rust_apache_license_vv_ersion_ec4775e3ad98b410"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec4775e3ad98b410)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec4775e3ad98b410)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec4775e3ad98b410)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec4775e3ad98b410)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec4775e3ad98b410)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec4775e3ad98b410)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec4775e3ad98b410)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec4775e3ad98b410)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec4775e3ad98b410)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec4775e3ad98b410)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec4775e3ad98b410)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec4775e3ad98b410)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec4775e3ad98b410)]
    fn reference_ec4775e3ad98b410(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec4775e3ad98b410"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dbc7e4bb7d9b9f17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DBC7E4BB7D9B9F17,
        GROUP_NAME,
        "count_java_mozilla_s_public_s_dbc7e4bb7d9b9f17"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dbc7e4bb7d9b9f17)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dbc7e4bb7d9b9f17)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dbc7e4bb7d9b9f17)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dbc7e4bb7d9b9f17)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dbc7e4bb7d9b9f17)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dbc7e4bb7d9b9f17)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dbc7e4bb7d9b9f17)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dbc7e4bb7d9b9f17)]
    #[bench::space_run(args = (8usize), setup = setup_native_dbc7e4bb7d9b9f17)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dbc7e4bb7d9b9f17)]
    #[bench::alternating(args = (10usize), setup = setup_native_dbc7e4bb7d9b9f17)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dbc7e4bb7d9b9f17)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dbc7e4bb7d9b9f17)]
    fn native_dbc7e4bb7d9b9f17(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dbc7e4bb7d9b9f17"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dbc7e4bb7d9b9f17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DBC7E4BB7D9B9F17,
        GROUP_NAME,
        "count_rust_mozilla_s_public_s_dbc7e4bb7d9b9f17"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dbc7e4bb7d9b9f17)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dbc7e4bb7d9b9f17)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dbc7e4bb7d9b9f17)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dbc7e4bb7d9b9f17)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dbc7e4bb7d9b9f17)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dbc7e4bb7d9b9f17)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dbc7e4bb7d9b9f17)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dbc7e4bb7d9b9f17)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dbc7e4bb7d9b9f17)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dbc7e4bb7d9b9f17)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dbc7e4bb7d9b9f17)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dbc7e4bb7d9b9f17)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dbc7e4bb7d9b9f17)]
    fn rust_dbc7e4bb7d9b9f17(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dbc7e4bb7d9b9f17"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dbc7e4bb7d9b9f17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DBC7E4BB7D9B9F17,
        GROUP_NAME,
        "count_rust_mozilla_s_public_s_dbc7e4bb7d9b9f17"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dbc7e4bb7d9b9f17)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dbc7e4bb7d9b9f17)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dbc7e4bb7d9b9f17)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dbc7e4bb7d9b9f17)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dbc7e4bb7d9b9f17)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dbc7e4bb7d9b9f17)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dbc7e4bb7d9b9f17)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dbc7e4bb7d9b9f17)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dbc7e4bb7d9b9f17)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dbc7e4bb7d9b9f17)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dbc7e4bb7d9b9f17)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dbc7e4bb7d9b9f17)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dbc7e4bb7d9b9f17)]
    fn reference_dbc7e4bb7d9b9f17(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dbc7e4bb7d9b9f17"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2410bf57b01e1968(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2410BF57B01E1968,
        GROUP_NAME,
        "count_java_r_eject_s_2410bf57b01e1968"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2410bf57b01e1968)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2410bf57b01e1968)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2410bf57b01e1968)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2410bf57b01e1968)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2410bf57b01e1968)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2410bf57b01e1968)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2410bf57b01e1968)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2410bf57b01e1968)]
    #[bench::space_run(args = (8usize), setup = setup_native_2410bf57b01e1968)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2410bf57b01e1968)]
    #[bench::alternating(args = (10usize), setup = setup_native_2410bf57b01e1968)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2410bf57b01e1968)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2410bf57b01e1968)]
    fn native_2410bf57b01e1968(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2410bf57b01e1968"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2410bf57b01e1968(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2410BF57B01E1968,
        GROUP_NAME,
        "count_rust_r_eject_s_2410bf57b01e1968"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2410bf57b01e1968)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2410bf57b01e1968)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2410bf57b01e1968)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2410bf57b01e1968)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2410bf57b01e1968)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2410bf57b01e1968)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2410bf57b01e1968)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2410bf57b01e1968)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2410bf57b01e1968)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2410bf57b01e1968)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2410bf57b01e1968)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2410bf57b01e1968)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2410bf57b01e1968)]
    fn rust_2410bf57b01e1968(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2410bf57b01e1968"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2410bf57b01e1968(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2410BF57B01E1968,
        GROUP_NAME,
        "count_rust_r_eject_s_2410bf57b01e1968"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2410bf57b01e1968)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2410bf57b01e1968)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2410bf57b01e1968)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2410bf57b01e1968)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2410bf57b01e1968)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2410bf57b01e1968)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2410bf57b01e1968)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2410bf57b01e1968)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2410bf57b01e1968)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2410bf57b01e1968)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2410bf57b01e1968)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2410bf57b01e1968)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2410bf57b01e1968)]
    fn reference_2410bf57b01e1968(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2410bf57b01e1968"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b2e528314764227a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B2E528314764227A,
        GROUP_NAME,
        "count_java_227_d_1_3_b2e528314764227a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b2e528314764227a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b2e528314764227a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b2e528314764227a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b2e528314764227a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b2e528314764227a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b2e528314764227a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b2e528314764227a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b2e528314764227a)]
    #[bench::space_run(args = (8usize), setup = setup_native_b2e528314764227a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b2e528314764227a)]
    #[bench::alternating(args = (10usize), setup = setup_native_b2e528314764227a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b2e528314764227a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b2e528314764227a)]
    fn native_b2e528314764227a(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b2e528314764227a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b2e528314764227a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B2E528314764227A,
        GROUP_NAME,
        "count_rust_227_d_1_3_b2e528314764227a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b2e528314764227a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b2e528314764227a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b2e528314764227a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b2e528314764227a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b2e528314764227a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b2e528314764227a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b2e528314764227a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b2e528314764227a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b2e528314764227a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b2e528314764227a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b2e528314764227a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b2e528314764227a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b2e528314764227a)]
    fn rust_b2e528314764227a(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b2e528314764227a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b2e528314764227a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B2E528314764227A,
        GROUP_NAME,
        "count_rust_227_d_1_3_b2e528314764227a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b2e528314764227a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b2e528314764227a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b2e528314764227a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b2e528314764227a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b2e528314764227a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b2e528314764227a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b2e528314764227a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b2e528314764227a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b2e528314764227a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b2e528314764227a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b2e528314764227a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b2e528314764227a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b2e528314764227a)]
    fn reference_b2e528314764227a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b2e528314764227a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20bbd0427ea9ce25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_20BBD0427EA9CE25,
        GROUP_NAME,
        "count_rust_pattern_20bbd0427ea9ce25"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_20bbd0427ea9ce25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20bbd0427ea9ce25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20bbd0427ea9ce25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20bbd0427ea9ce25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20bbd0427ea9ce25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20bbd0427ea9ce25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20bbd0427ea9ce25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20bbd0427ea9ce25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20bbd0427ea9ce25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20bbd0427ea9ce25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20bbd0427ea9ce25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20bbd0427ea9ce25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20bbd0427ea9ce25)]
    fn rust_20bbd0427ea9ce25(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20bbd0427ea9ce25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20bbd0427ea9ce25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20BBD0427EA9CE25,
        GROUP_NAME,
        "count_rust_pattern_20bbd0427ea9ce25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20bbd0427ea9ce25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20bbd0427ea9ce25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20bbd0427ea9ce25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20bbd0427ea9ce25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20bbd0427ea9ce25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20bbd0427ea9ce25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20bbd0427ea9ce25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20bbd0427ea9ce25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20bbd0427ea9ce25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20bbd0427ea9ce25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20bbd0427ea9ce25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20bbd0427ea9ce25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20bbd0427ea9ce25)]
    fn reference_20bbd0427ea9ce25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20bbd0427ea9ce25"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5a75b33aac8ad582(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5A75B33AAC8AD582,
        GROUP_NAME,
        "count_java_common_development_and_distr_5a75b33aac8ad582"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5a75b33aac8ad582)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5a75b33aac8ad582)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5a75b33aac8ad582)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5a75b33aac8ad582)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5a75b33aac8ad582)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5a75b33aac8ad582)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5a75b33aac8ad582)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5a75b33aac8ad582)]
    #[bench::space_run(args = (8usize), setup = setup_native_5a75b33aac8ad582)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5a75b33aac8ad582)]
    #[bench::alternating(args = (10usize), setup = setup_native_5a75b33aac8ad582)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5a75b33aac8ad582)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5a75b33aac8ad582)]
    fn native_5a75b33aac8ad582(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5a75b33aac8ad582"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a75b33aac8ad582(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5A75B33AAC8AD582,
        GROUP_NAME,
        "count_rust_common_development_and_distr_5a75b33aac8ad582"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5a75b33aac8ad582)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a75b33aac8ad582)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a75b33aac8ad582)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a75b33aac8ad582)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a75b33aac8ad582)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a75b33aac8ad582)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a75b33aac8ad582)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a75b33aac8ad582)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a75b33aac8ad582)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a75b33aac8ad582)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a75b33aac8ad582)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a75b33aac8ad582)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a75b33aac8ad582)]
    fn rust_5a75b33aac8ad582(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a75b33aac8ad582"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a75b33aac8ad582(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A75B33AAC8AD582,
        GROUP_NAME,
        "count_rust_common_development_and_distr_5a75b33aac8ad582"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a75b33aac8ad582)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a75b33aac8ad582)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a75b33aac8ad582)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a75b33aac8ad582)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a75b33aac8ad582)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a75b33aac8ad582)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a75b33aac8ad582)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a75b33aac8ad582)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a75b33aac8ad582)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a75b33aac8ad582)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a75b33aac8ad582)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a75b33aac8ad582)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a75b33aac8ad582)]
    fn reference_5a75b33aac8ad582(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a75b33aac8ad582"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5a75b43aac8ad735(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5A75B43AAC8AD735,
        GROUP_NAME,
        "count_java_common_development_and_distr_5a75b43aac8ad735"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5a75b43aac8ad735)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5a75b43aac8ad735)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5a75b43aac8ad735)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5a75b43aac8ad735)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5a75b43aac8ad735)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5a75b43aac8ad735)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5a75b43aac8ad735)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5a75b43aac8ad735)]
    #[bench::space_run(args = (8usize), setup = setup_native_5a75b43aac8ad735)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5a75b43aac8ad735)]
    #[bench::alternating(args = (10usize), setup = setup_native_5a75b43aac8ad735)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5a75b43aac8ad735)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5a75b43aac8ad735)]
    fn native_5a75b43aac8ad735(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5a75b43aac8ad735"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a75b43aac8ad735(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5A75B43AAC8AD735,
        GROUP_NAME,
        "count_rust_common_development_and_distr_5a75b43aac8ad735"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5a75b43aac8ad735)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a75b43aac8ad735)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a75b43aac8ad735)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a75b43aac8ad735)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a75b43aac8ad735)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a75b43aac8ad735)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a75b43aac8ad735)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a75b43aac8ad735)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a75b43aac8ad735)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a75b43aac8ad735)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a75b43aac8ad735)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a75b43aac8ad735)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a75b43aac8ad735)]
    fn rust_5a75b43aac8ad735(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a75b43aac8ad735"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a75b43aac8ad735(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A75B43AAC8AD735,
        GROUP_NAME,
        "count_rust_common_development_and_distr_5a75b43aac8ad735"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a75b43aac8ad735)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a75b43aac8ad735)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a75b43aac8ad735)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a75b43aac8ad735)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a75b43aac8ad735)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a75b43aac8ad735)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a75b43aac8ad735)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a75b43aac8ad735)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a75b43aac8ad735)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a75b43aac8ad735)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a75b43aac8ad735)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a75b43aac8ad735)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a75b43aac8ad735)]
    fn reference_5a75b43aac8ad735(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a75b43aac8ad735"
        );
        std::hint::black_box(result)
    }
    fn setup_native_900b0e77fa62fc3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_900B0E77FA62FC3B,
        GROUP_NAME,
        "count_java_mozilla_public_license_versi_900b0e77fa62fc3b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_900b0e77fa62fc3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_900b0e77fa62fc3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_900b0e77fa62fc3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_900b0e77fa62fc3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_900b0e77fa62fc3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_900b0e77fa62fc3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_900b0e77fa62fc3b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_900b0e77fa62fc3b)]
    #[bench::space_run(args = (8usize), setup = setup_native_900b0e77fa62fc3b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_900b0e77fa62fc3b)]
    #[bench::alternating(args = (10usize), setup = setup_native_900b0e77fa62fc3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_900b0e77fa62fc3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_900b0e77fa62fc3b)]
    fn native_900b0e77fa62fc3b(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_900b0e77fa62fc3b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_900b0e77fa62fc3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_900B0E77FA62FC3B,
        GROUP_NAME,
        "count_rust_mozilla_public_license_versi_900b0e77fa62fc3b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_900b0e77fa62fc3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_900b0e77fa62fc3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_900b0e77fa62fc3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_900b0e77fa62fc3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_900b0e77fa62fc3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_900b0e77fa62fc3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_900b0e77fa62fc3b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_900b0e77fa62fc3b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_900b0e77fa62fc3b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_900b0e77fa62fc3b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_900b0e77fa62fc3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_900b0e77fa62fc3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_900b0e77fa62fc3b)]
    fn rust_900b0e77fa62fc3b(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_900b0e77fa62fc3b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_900b0e77fa62fc3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_900B0E77FA62FC3B,
        GROUP_NAME,
        "count_rust_mozilla_public_license_versi_900b0e77fa62fc3b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_900b0e77fa62fc3b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_900b0e77fa62fc3b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_900b0e77fa62fc3b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_900b0e77fa62fc3b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_900b0e77fa62fc3b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_900b0e77fa62fc3b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_900b0e77fa62fc3b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_900b0e77fa62fc3b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_900b0e77fa62fc3b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_900b0e77fa62fc3b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_900b0e77fa62fc3b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_900b0e77fa62fc3b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_900b0e77fa62fc3b)]
    fn reference_900b0e77fa62fc3b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_900b0e77fa62fc3b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9e43422e29de2176(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9E43422E29DE2176,
        GROUP_NAME,
        "count_java_gnu_lesser_general_public_9e43422e29de2176"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9e43422e29de2176)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9e43422e29de2176)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9e43422e29de2176)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9e43422e29de2176)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9e43422e29de2176)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9e43422e29de2176)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9e43422e29de2176)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9e43422e29de2176)]
    #[bench::space_run(args = (8usize), setup = setup_native_9e43422e29de2176)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9e43422e29de2176)]
    #[bench::alternating(args = (10usize), setup = setup_native_9e43422e29de2176)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9e43422e29de2176)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9e43422e29de2176)]
    fn native_9e43422e29de2176(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9e43422e29de2176"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e43422e29de2176(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9E43422E29DE2176,
        GROUP_NAME,
        "count_rust_gnu_lesser_general_public_9e43422e29de2176"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9e43422e29de2176)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e43422e29de2176)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e43422e29de2176)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e43422e29de2176)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e43422e29de2176)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e43422e29de2176)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e43422e29de2176)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e43422e29de2176)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e43422e29de2176)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e43422e29de2176)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e43422e29de2176)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e43422e29de2176)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e43422e29de2176)]
    fn rust_9e43422e29de2176(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e43422e29de2176"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e43422e29de2176(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E43422E29DE2176,
        GROUP_NAME,
        "count_rust_gnu_lesser_general_public_9e43422e29de2176"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e43422e29de2176)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e43422e29de2176)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e43422e29de2176)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e43422e29de2176)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e43422e29de2176)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e43422e29de2176)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e43422e29de2176)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e43422e29de2176)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e43422e29de2176)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e43422e29de2176)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e43422e29de2176)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e43422e29de2176)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e43422e29de2176)]
    fn reference_9e43422e29de2176(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e43422e29de2176"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d949d518a21d147d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D949D518A21D147D,
        GROUP_NAME,
        "count_java_shot_private_d949d518a21d147d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d949d518a21d147d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d949d518a21d147d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d949d518a21d147d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d949d518a21d147d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d949d518a21d147d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d949d518a21d147d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d949d518a21d147d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d949d518a21d147d)]
    #[bench::space_run(args = (8usize), setup = setup_native_d949d518a21d147d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d949d518a21d147d)]
    #[bench::alternating(args = (10usize), setup = setup_native_d949d518a21d147d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d949d518a21d147d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d949d518a21d147d)]
    fn native_d949d518a21d147d(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d949d518a21d147d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d949d518a21d147d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D949D518A21D147D,
        GROUP_NAME,
        "count_rust_shot_private_d949d518a21d147d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d949d518a21d147d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d949d518a21d147d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d949d518a21d147d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d949d518a21d147d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d949d518a21d147d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d949d518a21d147d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d949d518a21d147d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d949d518a21d147d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d949d518a21d147d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d949d518a21d147d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d949d518a21d147d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d949d518a21d147d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d949d518a21d147d)]
    fn rust_d949d518a21d147d(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d949d518a21d147d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d949d518a21d147d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D949D518A21D147D,
        GROUP_NAME,
        "count_rust_shot_private_d949d518a21d147d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d949d518a21d147d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d949d518a21d147d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d949d518a21d147d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d949d518a21d147d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d949d518a21d147d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d949d518a21d147d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d949d518a21d147d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d949d518a21d147d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d949d518a21d147d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d949d518a21d147d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d949d518a21d147d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d949d518a21d147d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d949d518a21d147d)]
    fn reference_d949d518a21d147d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d949d518a21d147d"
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
                criterion::BenchmarkId::new(NATIVE_DAA61AE9B0618980.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_daa61ae9b0618980(regime);
                    bencher.iter(|| native_daa61ae9b0618980(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DAA61AE9B0618980.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_daa61ae9b0618980(regime);
                    bencher.iter(|| rust_daa61ae9b0618980(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DAA61AE9B0618980.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_daa61ae9b0618980(regime);
                    bencher.iter(|| reference_daa61ae9b0618980(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A48AF41217F1BB1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a48af41217f1bb1(regime);
                    bencher.iter(|| native_7a48af41217f1bb1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A48AF41217F1BB1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a48af41217f1bb1(regime);
                    bencher.iter(|| rust_7a48af41217f1bb1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A48AF41217F1BB1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a48af41217f1bb1(regime);
                    bencher.iter(|| reference_7a48af41217f1bb1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E5D567223086A0A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e5d567223086a0a1(regime);
                    bencher.iter(|| native_e5d567223086a0a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E5D567223086A0A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e5d567223086a0a1(regime);
                    bencher.iter(|| rust_e5d567223086a0a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E5D567223086A0A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e5d567223086a0a1(regime);
                    bencher.iter(|| reference_e5d567223086a0a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ADE73F9F6568F738.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ade73f9f6568f738(regime);
                    bencher.iter(|| native_ade73f9f6568f738(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ADE73F9F6568F738.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ade73f9f6568f738(regime);
                    bencher.iter(|| rust_ade73f9f6568f738(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ADE73F9F6568F738.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ade73f9f6568f738(regime);
                    bencher.iter(|| reference_ade73f9f6568f738(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4F7D703129F496C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4f7d703129f496c8(regime);
                    bencher.iter(|| native_4f7d703129f496c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4F7D703129F496C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4f7d703129f496c8(regime);
                    bencher.iter(|| rust_4f7d703129f496c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4F7D703129F496C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4f7d703129f496c8(regime);
                    bencher.iter(|| reference_4f7d703129f496c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ADC4DFA2F5DE3877.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_adc4dfa2f5de3877(regime);
                    bencher.iter(|| native_adc4dfa2f5de3877(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ADC4DFA2F5DE3877.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_adc4dfa2f5de3877(regime);
                    bencher.iter(|| rust_adc4dfa2f5de3877(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ADC4DFA2F5DE3877.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_adc4dfa2f5de3877(regime);
                    bencher.iter(|| reference_adc4dfa2f5de3877(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B065F2C373EFFF9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b065f2c373efff9f(regime);
                    bencher.iter(|| native_b065f2c373efff9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B065F2C373EFFF9F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b065f2c373efff9f(regime);
                    bencher.iter(|| rust_b065f2c373efff9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B065F2C373EFFF9F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b065f2c373efff9f(regime);
                    bencher.iter(|| reference_b065f2c373efff9f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B3D994EEF399D04E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b3d994eef399d04e(regime);
                    bencher.iter(|| native_b3d994eef399d04e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B3D994EEF399D04E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b3d994eef399d04e(regime);
                    bencher.iter(|| rust_b3d994eef399d04e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B3D994EEF399D04E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b3d994eef399d04e(regime);
                    bencher.iter(|| reference_b3d994eef399d04e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B84EFBA7026DEFC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b84efba7026defc4(regime);
                    bencher.iter(|| native_b84efba7026defc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B84EFBA7026DEFC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b84efba7026defc4(regime);
                    bencher.iter(|| rust_b84efba7026defc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B84EFBA7026DEFC4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b84efba7026defc4(regime);
                    bencher.iter(|| reference_b84efba7026defc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F3EDA52FE81F3E89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f3eda52fe81f3e89(regime);
                    bencher.iter(|| native_f3eda52fe81f3e89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F3EDA52FE81F3E89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f3eda52fe81f3e89(regime);
                    bencher.iter(|| rust_f3eda52fe81f3e89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3EDA52FE81F3E89.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3eda52fe81f3e89(regime);
                    bencher.iter(|| reference_f3eda52fe81f3e89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A344D3113CADA4E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a344d3113cada4e1(regime);
                    bencher.iter(|| native_a344d3113cada4e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A344D3113CADA4E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a344d3113cada4e1(regime);
                    bencher.iter(|| rust_a344d3113cada4e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A344D3113CADA4E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a344d3113cada4e1(regime);
                    bencher.iter(|| reference_a344d3113cada4e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0BA03674CB3ECFED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0ba03674cb3ecfed(regime);
                    bencher.iter(|| native_0ba03674cb3ecfed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0BA03674CB3ECFED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0ba03674cb3ecfed(regime);
                    bencher.iter(|| rust_0ba03674cb3ecfed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0BA03674CB3ECFED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ba03674cb3ecfed(regime);
                    bencher.iter(|| reference_0ba03674cb3ecfed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B3529B5A01E6EA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b3529b5a01e6ea5(regime);
                    bencher.iter(|| native_7b3529b5a01e6ea5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B3529B5A01E6EA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b3529b5a01e6ea5(regime);
                    bencher.iter(|| rust_7b3529b5a01e6ea5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B3529B5A01E6EA5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b3529b5a01e6ea5(regime);
                    bencher.iter(|| reference_7b3529b5a01e6ea5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_95568C5423F43D55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_95568c5423f43d55(regime);
                    bencher.iter(|| native_95568c5423f43d55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_95568C5423F43D55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_95568c5423f43d55(regime);
                    bencher.iter(|| rust_95568c5423f43d55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95568C5423F43D55.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95568c5423f43d55(regime);
                    bencher.iter(|| reference_95568c5423f43d55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EE68FD49A4EEA12D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ee68fd49a4eea12d(regime);
                    bencher.iter(|| native_ee68fd49a4eea12d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE68FD49A4EEA12D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee68fd49a4eea12d(regime);
                    bencher.iter(|| rust_ee68fd49a4eea12d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE68FD49A4EEA12D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee68fd49a4eea12d(regime);
                    bencher.iter(|| reference_ee68fd49a4eea12d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18685F8334C02155.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18685f8334c02155(regime);
                    bencher.iter(|| rust_18685f8334c02155(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18685F8334C02155.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18685f8334c02155(regime);
                    bencher.iter(|| reference_18685f8334c02155(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2412EAB49DB16CAA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2412eab49db16caa(regime);
                    bencher.iter(|| rust_2412eab49db16caa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2412EAB49DB16CAA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2412eab49db16caa(regime);
                    bencher.iter(|| reference_2412eab49db16caa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6039F32BE42B2FEF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6039f32be42b2fef(regime);
                    bencher.iter(|| rust_6039f32be42b2fef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6039F32BE42B2FEF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6039f32be42b2fef(regime);
                    bencher.iter(|| reference_6039f32be42b2fef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_60EE4753D0CC6CEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_60ee4753d0cc6cee(regime);
                    bencher.iter(|| rust_60ee4753d0cc6cee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_60EE4753D0CC6CEE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_60ee4753d0cc6cee(regime);
                    bencher.iter(|| reference_60ee4753d0cc6cee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_72EE6C1F9BB714E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_72ee6c1f9bb714e4(regime);
                    bencher.iter(|| native_72ee6c1f9bb714e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_72EE6C1F9BB714E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_72ee6c1f9bb714e4(regime);
                    bencher.iter(|| rust_72ee6c1f9bb714e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72EE6C1F9BB714E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72ee6c1f9bb714e4(regime);
                    bencher.iter(|| reference_72ee6c1f9bb714e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BEBE7BCB056D372C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bebe7bcb056d372c(regime);
                    bencher.iter(|| native_bebe7bcb056d372c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BEBE7BCB056D372C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bebe7bcb056d372c(regime);
                    bencher.iter(|| rust_bebe7bcb056d372c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BEBE7BCB056D372C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bebe7bcb056d372c(regime);
                    bencher.iter(|| reference_bebe7bcb056d372c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_99FFF47FB8B0049F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_99fff47fb8b0049f(regime);
                    bencher.iter(|| native_99fff47fb8b0049f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99FFF47FB8B0049F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99fff47fb8b0049f(regime);
                    bencher.iter(|| rust_99fff47fb8b0049f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99FFF47FB8B0049F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99fff47fb8b0049f(regime);
                    bencher.iter(|| reference_99fff47fb8b0049f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC4775E3AD98B410.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec4775e3ad98b410(regime);
                    bencher.iter(|| native_ec4775e3ad98b410(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC4775E3AD98B410.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec4775e3ad98b410(regime);
                    bencher.iter(|| rust_ec4775e3ad98b410(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC4775E3AD98B410.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec4775e3ad98b410(regime);
                    bencher.iter(|| reference_ec4775e3ad98b410(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DBC7E4BB7D9B9F17.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dbc7e4bb7d9b9f17(regime);
                    bencher.iter(|| native_dbc7e4bb7d9b9f17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DBC7E4BB7D9B9F17.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dbc7e4bb7d9b9f17(regime);
                    bencher.iter(|| rust_dbc7e4bb7d9b9f17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DBC7E4BB7D9B9F17.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dbc7e4bb7d9b9f17(regime);
                    bencher.iter(|| reference_dbc7e4bb7d9b9f17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2410BF57B01E1968.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2410bf57b01e1968(regime);
                    bencher.iter(|| native_2410bf57b01e1968(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2410BF57B01E1968.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2410bf57b01e1968(regime);
                    bencher.iter(|| rust_2410bf57b01e1968(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2410BF57B01E1968.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2410bf57b01e1968(regime);
                    bencher.iter(|| reference_2410bf57b01e1968(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B2E528314764227A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b2e528314764227a(regime);
                    bencher.iter(|| native_b2e528314764227a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B2E528314764227A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b2e528314764227a(regime);
                    bencher.iter(|| rust_b2e528314764227a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B2E528314764227A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b2e528314764227a(regime);
                    bencher.iter(|| reference_b2e528314764227a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20BBD0427EA9CE25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20bbd0427ea9ce25(regime);
                    bencher.iter(|| rust_20bbd0427ea9ce25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20BBD0427EA9CE25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20bbd0427ea9ce25(regime);
                    bencher.iter(|| reference_20bbd0427ea9ce25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5A75B33AAC8AD582.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5a75b33aac8ad582(regime);
                    bencher.iter(|| native_5a75b33aac8ad582(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A75B33AAC8AD582.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a75b33aac8ad582(regime);
                    bencher.iter(|| rust_5a75b33aac8ad582(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A75B33AAC8AD582.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a75b33aac8ad582(regime);
                    bencher.iter(|| reference_5a75b33aac8ad582(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5A75B43AAC8AD735.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5a75b43aac8ad735(regime);
                    bencher.iter(|| native_5a75b43aac8ad735(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A75B43AAC8AD735.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a75b43aac8ad735(regime);
                    bencher.iter(|| rust_5a75b43aac8ad735(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A75B43AAC8AD735.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a75b43aac8ad735(regime);
                    bencher.iter(|| reference_5a75b43aac8ad735(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_900B0E77FA62FC3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_900b0e77fa62fc3b(regime);
                    bencher.iter(|| native_900b0e77fa62fc3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_900B0E77FA62FC3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_900b0e77fa62fc3b(regime);
                    bencher.iter(|| rust_900b0e77fa62fc3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_900B0E77FA62FC3B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_900b0e77fa62fc3b(regime);
                    bencher.iter(|| reference_900b0e77fa62fc3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9E43422E29DE2176.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9e43422e29de2176(regime);
                    bencher.iter(|| native_9e43422e29de2176(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E43422E29DE2176.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e43422e29de2176(regime);
                    bencher.iter(|| rust_9e43422e29de2176(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E43422E29DE2176.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e43422e29de2176(regime);
                    bencher.iter(|| reference_9e43422e29de2176(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D949D518A21D147D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d949d518a21d147d(regime);
                    bencher.iter(|| native_d949d518a21d147d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D949D518A21D147D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d949d518a21d147d(regime);
                    bencher.iter(|| rust_d949d518a21d147d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D949D518A21D147D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d949d518a21d147d(regime);
                    bencher.iter(|| reference_d949d518a21d147d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_DAA61AE9B0618980 , RUST_DAA61AE9B0618980 , REFERENCE_DAA61AE9B0618980 , NATIVE_7A48AF41217F1BB1 , RUST_7A48AF41217F1BB1 , REFERENCE_7A48AF41217F1BB1 , NATIVE_E5D567223086A0A1 , RUST_E5D567223086A0A1 , REFERENCE_E5D567223086A0A1 , NATIVE_ADE73F9F6568F738 , RUST_ADE73F9F6568F738 , REFERENCE_ADE73F9F6568F738 , NATIVE_4F7D703129F496C8 , RUST_4F7D703129F496C8 , REFERENCE_4F7D703129F496C8 , NATIVE_ADC4DFA2F5DE3877 , RUST_ADC4DFA2F5DE3877 , REFERENCE_ADC4DFA2F5DE3877 , NATIVE_B065F2C373EFFF9F , RUST_B065F2C373EFFF9F , REFERENCE_B065F2C373EFFF9F , NATIVE_B3D994EEF399D04E , RUST_B3D994EEF399D04E , REFERENCE_B3D994EEF399D04E , NATIVE_B84EFBA7026DEFC4 , RUST_B84EFBA7026DEFC4 , REFERENCE_B84EFBA7026DEFC4 , NATIVE_F3EDA52FE81F3E89 , RUST_F3EDA52FE81F3E89 , REFERENCE_F3EDA52FE81F3E89 , NATIVE_A344D3113CADA4E1 , RUST_A344D3113CADA4E1 , REFERENCE_A344D3113CADA4E1 , NATIVE_0BA03674CB3ECFED , RUST_0BA03674CB3ECFED , REFERENCE_0BA03674CB3ECFED , NATIVE_7B3529B5A01E6EA5 , RUST_7B3529B5A01E6EA5 , REFERENCE_7B3529B5A01E6EA5 , NATIVE_95568C5423F43D55 , RUST_95568C5423F43D55 , REFERENCE_95568C5423F43D55 , NATIVE_EE68FD49A4EEA12D , RUST_EE68FD49A4EEA12D , REFERENCE_EE68FD49A4EEA12D , RUST_18685F8334C02155 , REFERENCE_18685F8334C02155 , RUST_2412EAB49DB16CAA , REFERENCE_2412EAB49DB16CAA , RUST_6039F32BE42B2FEF , REFERENCE_6039F32BE42B2FEF , RUST_60EE4753D0CC6CEE , REFERENCE_60EE4753D0CC6CEE , NATIVE_72EE6C1F9BB714E4 , RUST_72EE6C1F9BB714E4 , REFERENCE_72EE6C1F9BB714E4 , NATIVE_BEBE7BCB056D372C , RUST_BEBE7BCB056D372C , REFERENCE_BEBE7BCB056D372C , NATIVE_99FFF47FB8B0049F , RUST_99FFF47FB8B0049F , REFERENCE_99FFF47FB8B0049F , NATIVE_EC4775E3AD98B410 , RUST_EC4775E3AD98B410 , REFERENCE_EC4775E3AD98B410 , NATIVE_DBC7E4BB7D9B9F17 , RUST_DBC7E4BB7D9B9F17 , REFERENCE_DBC7E4BB7D9B9F17 , NATIVE_2410BF57B01E1968 , RUST_2410BF57B01E1968 , REFERENCE_2410BF57B01E1968 , NATIVE_B2E528314764227A , RUST_B2E528314764227A , REFERENCE_B2E528314764227A , RUST_20BBD0427EA9CE25 , REFERENCE_20BBD0427EA9CE25 , NATIVE_5A75B33AAC8AD582 , RUST_5A75B33AAC8AD582 , REFERENCE_5A75B33AAC8AD582 , NATIVE_5A75B43AAC8AD735 , RUST_5A75B43AAC8AD735 , REFERENCE_5A75B43AAC8AD735 , NATIVE_900B0E77FA62FC3B , RUST_900B0E77FA62FC3B , REFERENCE_900B0E77FA62FC3B , NATIVE_9E43422E29DE2176 , RUST_9E43422E29DE2176 , REFERENCE_9E43422E29DE2176 , NATIVE_D949D518A21D147D , RUST_D949D518A21D147D , REFERENCE_D949D518A21D147D] , } , } ,);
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
