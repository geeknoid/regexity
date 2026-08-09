//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_repeat_unicode_005";
regexity::regex!(Native0, "\\(L([^;]+);\\)Z", dialect = Java);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\(L([^;]+);\\)Z", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "P(\\d+)W", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "P(\\d+)W", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "Checked out revision (\\d+)\\.", dialect = Java);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "Checked out revision (\\d+)\\.", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "Updated external to revision (\\d+)\\.",
    dialect = Java
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "Updated external to revision (\\d+)\\.",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "At revision (\\d+)\\.", dialect = Java);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "At revision (\\d+)\\.", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\{\\{(.+)\\}\\}", dialect = Java);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\{\\{(.+)\\}\\}", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "<\\{(.+)\\}>", dialect = Java);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "<\\{(.+)\\}>", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\$\\{([^\\s}]+)}", dialect = Java);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\$\\{([^\\s}]+)}", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\{([^}]+)}", dialect = Java);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\{([^}]+)}", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\$\\{([^}]+)}", dialect = Java);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\$\\{([^}]+)}", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "External at revision (\\d+)\\.", dialect = Java);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "External at revision (\\d+)\\.", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[$][{]([^}]+)[}]", dialect = Java);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[$][{]([^}]+)[}]", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "Checked out external at revision (\\d+)\\.",
    dialect = Java
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "Checked out external at revision (\\d+)\\.",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "P(\\d{4})-(\\d{2})-(\\d{2})T(\\d{2}):(\\d{2}):(\\d{2})",
    dialect = Java
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "P(\\d{4})-(\\d{2})-(\\d{2})T(\\d{2}):(\\d{2}):(\\d{2})",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "bitField(\\d{1,4})_", dialect = Java);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "bitField(\\d{1,4})_", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\{\\{(.*?)}}", dialect = Java);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\{\\{(.*?)}}", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\{(.*?)\\}", dialect = Java);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\{(.*?)\\}", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\[L(.*?);", dialect = Java);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\[L(.*?);", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "%(.*?)%", dialect = Java);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "%(.*?)%", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "```(.*)", dialect = Java);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "```(.*)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "Authentication realm: (.*)\\s?", dialect = Java);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "Authentication realm: (.*)\\s?", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "/users/(\\w*)/?", dialect = Java);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "/users/(\\w*)/?", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\\tat (.*)\\.(.*)\\((.*):(\\d*)\\)",
    dialect = Java
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\tat (.*)\\.(.*)\\((.*):(\\d*)\\)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "'([^ ]*)'", dialect = Java);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "'([^ ]*)'", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "-----BEGIN (.*)-----", dialect = Java);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "-----BEGIN (.*)-----", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "-(\\S*)\\.", dialect = Java);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "-(\\S*)\\.", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "-----END (.*)----", dialect = Java);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "-----END (.*)----", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "<string>(.*)</string>", dialect = Java);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "<string>(.*)</string>", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "'([^']*)'", dialect = Java);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "'([^']*)'", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "can't merge a non object mapping \\[(.*)\\] with an object mapping",
    dialect = Java
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "can't merge a non object mapping \\[(.*)\\] with an object mapping",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "Hashtable<L([^;<]*);", dialect = Java);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "Hashtable<L([^;<]*);", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "tracker_([^:]*):.*", dialect = Java);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "tracker_([^:]*):.*", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 6507usize,
        id: "23404cdbf8105460",
        pattern: "\\(L([^;]+);\\)Z",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/main/java/edu/umd/cs/findbugs/detect/FindHEmismatch.java",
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
        index: 5045usize,
        id: "25ee43311567ad02",
        pattern: "P(\\d+)W",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/cql3/Duration.java",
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
        index: 4768usize,
        id: "38c3f25e44c9de09",
        pattern: "Checked out revision (\\d+)\\.",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/svn4idea/src/org/jetbrains/idea/svn/commandLine/UpdateOutputLineConverter.java",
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
        index: 5218usize,
        id: "470f5c7043d76177",
        pattern: "Updated external to revision (\\d+)\\.",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/svn4idea/src/org/jetbrains/idea/svn/commandLine/UpdateOutputLineConverter.java",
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
        index: 4642usize,
        id: "4aefcb66ab14b683",
        pattern: "At revision (\\d+)\\.",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/svn4idea/src/org/jetbrains/idea/svn/commandLine/UpdateOutputLineConverter.java",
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
        index: 8504usize,
        id: "4d2d34c4268cfeab",
        pattern: "\\{\\{(.+)\\}\\}",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/watcher/src/main/java/org/elasticsearch/xpack/watcher/condition/AbstractCompareCondition.java",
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
        index: 4344usize,
        id: "7104c2d443ceb0df",
        pattern: "<\\{(.+)\\}>",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/watcher/src/main/java/org/elasticsearch/xpack/watcher/condition/AbstractCompareCondition.java",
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
        index: 6310usize,
        id: "a86ba2e89d2f4c5d",
        pattern: "\\$\\{([^\\s}]+)}",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/utils/ChainedPropertyUtil.java",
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
        index: 8471usize,
        id: "ad29d4cd1573c586",
        pattern: "\\{([^}]+)}",
        engine: "Kotlin Regex (Java Pattern)",
        url: "https://github.com/ktorio/ktor/blob/127a09a20267e49191405d2bc1e4abe3dd33d349/ktor-compiler-plugin/src/io/ktor/openapi/ir/inference/ResourceRouteCallInference.kt",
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
        index: 6313usize,
        id: "c417b162de88afae",
        pattern: "\\$\\{([^}]+)}",
        engine: "Java Pattern",
        url: "https://github.com/apache/maven/blob/fc2cca364d269d77df24aea14ffcd92eba1105ad/impl/maven-cli/src/main/java/org/apache/maven/cling/invoker/mvnup/goals/CompatibilityFixStrategy.java",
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
        index: 4833usize,
        id: "cc1fb7eb8b25ead2",
        pattern: "External at revision (\\d+)\\.",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/svn4idea/src/org/jetbrains/idea/svn/commandLine/UpdateOutputLineConverter.java",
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
        index: 5353usize,
        id: "f2ef7536c7530c0c",
        pattern: "[$][{]([^}]+)[}]",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/common/src/main/java/org/keycloak/common/util/EnvUtil.java",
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
        index: 4767usize,
        id: "f542fcd030ad2901",
        pattern: "Checked out external at revision (\\d+)\\.",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/svn4idea/src/org/jetbrains/idea/svn/commandLine/UpdateOutputLineConverter.java",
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
        index: 5046usize,
        id: "8d9a80a349054613",
        pattern: "P(\\d{4})-(\\d{2})-(\\d{2})T(\\d{2}):(\\d{2}):(\\d{2})",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/cql3/Duration.java",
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
        index: 13106usize,
        id: "0f0abb4767ecc5e3",
        pattern: "bitField(\\d{1,4})_",
        engine: "Java Pattern",
        url: "https://github.com/google/gson/blob/dae37cf0fe12235b76fb09f01118a0a8c8823f42/proto/src/main/java/com/google/gson/protobuf/LegacyProtoTypeAdapterFactory.java",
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
        index: 8503usize,
        id: "5fbbd6f088cdffc1",
        pattern: "\\{\\{(.*?)}}",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/server/src/main/java/org/elasticsearch/index/mapper/DynamicTemplate.java",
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
        index: 8451usize,
        id: "63ef4014b02c29af",
        pattern: "\\{(.*?)\\}",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.jshell/share/classes/jdk/internal/jshell/tool/Feedback.java",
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
        index: 7390usize,
        id: "85fb62ae98065991",
        pattern: "\\[L(.*?);",
        engine: "Java Pattern",
        url: "https://github.com/apache/maven/blob/fc2cca364d269d77df24aea14ffcd92eba1105ad/impl/maven-di/src/main/java/org/apache/maven/di/impl/ReflectionUtils.java",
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
        index: 347usize,
        id: "fde21e8ef4b85a93",
        pattern: "%(.*?)%",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/util/StringUtils.java",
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
        index: 13037usize,
        id: "b04c481b955a7060",
        pattern: "```(.*)",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/build-tools-internal/src/main/java/org/elasticsearch/gradle/internal/doc/MdxSnippetParser.java",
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
        index: 4646usize,
        id: "d94468f24410e22b",
        pattern: "Authentication realm: (.*)\\s?",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/svn4idea/src/org/jetbrains/idea/svn/commandLine/TerminalUserNamePasswordModule.java",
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
        index: 3672usize,
        id: "fe125d6c551059bb",
        pattern: "/users/(\\w*)/?",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-registry/src/main/java/org/apache/hadoop/registry/server/dns/RegistryDNS.java",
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
        index: 8375usize,
        id: "e8a722c3fd960b4d",
        pattern: "\\tat (.*)\\.(.*)\\((.*):(\\d*)\\)",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-hdfs-project/hadoop-hdfs-rbf/src/main/java/org/apache/hadoop/hdfs/server/federation/router/RouterRpcClient.java",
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
        index: 468usize,
        id: "1caa7d3db47d21ee",
        pattern: "'([^ ]*)'",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/docs/maven-plugin/src/main/java/org/keycloak/guides/maven/Options.java",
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
        index: 3331usize,
        id: "4e4f6a8246d19aff",
        pattern: "-----BEGIN (.*)-----",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/adapters/saml/core/src/main/java/org/keycloak/adapters/saml/config/PemUtils.java",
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
        index: 3301usize,
        id: "5292ae21c9d131fa",
        pattern: "-(\\S*)\\.",
        engine: "Java Pattern",
        url: "https://github.com/spring-projects/spring-framework/blob/b28569119fe7193adb4035d156b00b701c810a89/spring-webmvc/src/main/java/org/springframework/web/servlet/resource/AbstractVersionStrategy.java",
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
        index: 3333usize,
        id: "81666275867fc808",
        pattern: "-----END (.*)----",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/adapters/saml/core/src/main/java/org/keycloak/adapters/saml/config/PemUtils.java",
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
        index: 4466usize,
        id: "87f04faf8faac9cb",
        pattern: "<string>(.*)</string>",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.desktop/macosx/classes/sun/lwawt/macosx/CDataTransferer.java",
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
        index: 470usize,
        id: "98a0b93dff662d07",
        pattern: "'([^']*)'",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/spellchecker/src/com/intellij/spellchecker/inspections/IdentifierSplitter.java",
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
        index: 13135usize,
        id: "d30b97c576761e60",
        pattern: "can't merge a non object mapping \\[(.*)\\] with an object mapping",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/ml/src/main/java/org/elasticsearch/xpack/ml/job/JobManager.java",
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
        index: 4881usize,
        id: "f25120230c28b204",
        pattern: "Hashtable<L([^;<]*);",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/main/java/edu/umd/cs/findbugs/detect/FindHEmismatch.java",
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
        index: 13822usize,
        id: "a68d4df7068e5cbd",
        pattern: "tracker_([^:]*):.*",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-tools/hadoop-gridmix/src/main/java/org/apache/hadoop/mapred/gridmix/JobCreator.java",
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
    fn setup_rust_23404cdbf8105460(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_23404CDBF8105460, GROUP_NAME, "count_rust_l_z_23404cdbf8105460")]
    #[bench::empty(args = (0usize), setup = setup_rust_23404cdbf8105460)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_23404cdbf8105460)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_23404cdbf8105460)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_23404cdbf8105460)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_23404cdbf8105460)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_23404cdbf8105460)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_23404cdbf8105460)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_23404cdbf8105460)]
    #[bench::space_run(args = (8usize), setup = setup_rust_23404cdbf8105460)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_23404cdbf8105460)]
    #[bench::alternating(args = (10usize), setup = setup_rust_23404cdbf8105460)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_23404cdbf8105460)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_23404cdbf8105460)]
    fn rust_23404cdbf8105460(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_23404cdbf8105460"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_23404cdbf8105460(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_23404CDBF8105460,
        GROUP_NAME,
        "count_rust_l_z_23404cdbf8105460"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_23404cdbf8105460)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_23404cdbf8105460)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_23404cdbf8105460)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_23404cdbf8105460)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_23404cdbf8105460)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_23404cdbf8105460)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_23404cdbf8105460)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_23404cdbf8105460)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_23404cdbf8105460)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_23404cdbf8105460)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_23404cdbf8105460)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_23404cdbf8105460)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_23404cdbf8105460)]
    fn reference_23404cdbf8105460(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_23404cdbf8105460"
        );
        std::hint::black_box(result)
    }
    fn setup_native_25ee43311567ad02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_25EE43311567AD02,
        GROUP_NAME,
        "count_java_p_d_w_25ee43311567ad02"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_25ee43311567ad02)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_25ee43311567ad02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_25ee43311567ad02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_25ee43311567ad02)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_25ee43311567ad02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_25ee43311567ad02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_25ee43311567ad02)]
    #[bench::zero_run(args = (7usize), setup = setup_native_25ee43311567ad02)]
    #[bench::space_run(args = (8usize), setup = setup_native_25ee43311567ad02)]
    #[bench::newline_run(args = (9usize), setup = setup_native_25ee43311567ad02)]
    #[bench::alternating(args = (10usize), setup = setup_native_25ee43311567ad02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_25ee43311567ad02)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_25ee43311567ad02)]
    fn native_25ee43311567ad02(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_25ee43311567ad02"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_25ee43311567ad02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_25EE43311567AD02, GROUP_NAME, "count_rust_p_d_w_25ee43311567ad02")]
    #[bench::empty(args = (0usize), setup = setup_rust_25ee43311567ad02)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_25ee43311567ad02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_25ee43311567ad02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_25ee43311567ad02)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_25ee43311567ad02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_25ee43311567ad02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_25ee43311567ad02)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_25ee43311567ad02)]
    #[bench::space_run(args = (8usize), setup = setup_rust_25ee43311567ad02)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_25ee43311567ad02)]
    #[bench::alternating(args = (10usize), setup = setup_rust_25ee43311567ad02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_25ee43311567ad02)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_25ee43311567ad02)]
    fn rust_25ee43311567ad02(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_25ee43311567ad02"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_25ee43311567ad02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_25EE43311567AD02,
        GROUP_NAME,
        "count_rust_p_d_w_25ee43311567ad02"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_25ee43311567ad02)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_25ee43311567ad02)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_25ee43311567ad02)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_25ee43311567ad02)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_25ee43311567ad02)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_25ee43311567ad02)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_25ee43311567ad02)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_25ee43311567ad02)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_25ee43311567ad02)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_25ee43311567ad02)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_25ee43311567ad02)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_25ee43311567ad02)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_25ee43311567ad02)]
    fn reference_25ee43311567ad02(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_25ee43311567ad02"
        );
        std::hint::black_box(result)
    }
    fn setup_native_38c3f25e44c9de09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_38C3F25E44C9DE09,
        GROUP_NAME,
        "count_java_checked_out_revision_d_38c3f25e44c9de09"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_38c3f25e44c9de09)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_38c3f25e44c9de09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_38c3f25e44c9de09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_38c3f25e44c9de09)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_38c3f25e44c9de09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_38c3f25e44c9de09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_38c3f25e44c9de09)]
    #[bench::zero_run(args = (7usize), setup = setup_native_38c3f25e44c9de09)]
    #[bench::space_run(args = (8usize), setup = setup_native_38c3f25e44c9de09)]
    #[bench::newline_run(args = (9usize), setup = setup_native_38c3f25e44c9de09)]
    #[bench::alternating(args = (10usize), setup = setup_native_38c3f25e44c9de09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_38c3f25e44c9de09)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_38c3f25e44c9de09)]
    fn native_38c3f25e44c9de09(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_38c3f25e44c9de09"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38c3f25e44c9de09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_38C3F25E44C9DE09,
        GROUP_NAME,
        "count_rust_checked_out_revision_d_38c3f25e44c9de09"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_38c3f25e44c9de09)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38c3f25e44c9de09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38c3f25e44c9de09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38c3f25e44c9de09)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38c3f25e44c9de09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38c3f25e44c9de09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38c3f25e44c9de09)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38c3f25e44c9de09)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38c3f25e44c9de09)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38c3f25e44c9de09)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38c3f25e44c9de09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38c3f25e44c9de09)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38c3f25e44c9de09)]
    fn rust_38c3f25e44c9de09(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38c3f25e44c9de09"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38c3f25e44c9de09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38C3F25E44C9DE09,
        GROUP_NAME,
        "count_rust_checked_out_revision_d_38c3f25e44c9de09"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38c3f25e44c9de09)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38c3f25e44c9de09)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38c3f25e44c9de09)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38c3f25e44c9de09)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38c3f25e44c9de09)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38c3f25e44c9de09)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38c3f25e44c9de09)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38c3f25e44c9de09)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38c3f25e44c9de09)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38c3f25e44c9de09)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38c3f25e44c9de09)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38c3f25e44c9de09)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38c3f25e44c9de09)]
    fn reference_38c3f25e44c9de09(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38c3f25e44c9de09"
        );
        std::hint::black_box(result)
    }
    fn setup_native_470f5c7043d76177(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_470F5C7043D76177,
        GROUP_NAME,
        "count_java_updated_external_to_revision_470f5c7043d76177"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_470f5c7043d76177)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_470f5c7043d76177)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_470f5c7043d76177)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_470f5c7043d76177)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_470f5c7043d76177)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_470f5c7043d76177)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_470f5c7043d76177)]
    #[bench::zero_run(args = (7usize), setup = setup_native_470f5c7043d76177)]
    #[bench::space_run(args = (8usize), setup = setup_native_470f5c7043d76177)]
    #[bench::newline_run(args = (9usize), setup = setup_native_470f5c7043d76177)]
    #[bench::alternating(args = (10usize), setup = setup_native_470f5c7043d76177)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_470f5c7043d76177)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_470f5c7043d76177)]
    fn native_470f5c7043d76177(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_470f5c7043d76177"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_470f5c7043d76177(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_470F5C7043D76177,
        GROUP_NAME,
        "count_rust_updated_external_to_revision_470f5c7043d76177"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_470f5c7043d76177)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_470f5c7043d76177)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_470f5c7043d76177)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_470f5c7043d76177)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_470f5c7043d76177)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_470f5c7043d76177)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_470f5c7043d76177)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_470f5c7043d76177)]
    #[bench::space_run(args = (8usize), setup = setup_rust_470f5c7043d76177)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_470f5c7043d76177)]
    #[bench::alternating(args = (10usize), setup = setup_rust_470f5c7043d76177)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_470f5c7043d76177)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_470f5c7043d76177)]
    fn rust_470f5c7043d76177(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_470f5c7043d76177"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_470f5c7043d76177(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_470F5C7043D76177,
        GROUP_NAME,
        "count_rust_updated_external_to_revision_470f5c7043d76177"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_470f5c7043d76177)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_470f5c7043d76177)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_470f5c7043d76177)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_470f5c7043d76177)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_470f5c7043d76177)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_470f5c7043d76177)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_470f5c7043d76177)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_470f5c7043d76177)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_470f5c7043d76177)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_470f5c7043d76177)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_470f5c7043d76177)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_470f5c7043d76177)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_470f5c7043d76177)]
    fn reference_470f5c7043d76177(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_470f5c7043d76177"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4aefcb66ab14b683(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4AEFCB66AB14B683,
        GROUP_NAME,
        "count_java_at_revision_d_4aefcb66ab14b683"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4aefcb66ab14b683)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4aefcb66ab14b683)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4aefcb66ab14b683)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4aefcb66ab14b683)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4aefcb66ab14b683)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4aefcb66ab14b683)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4aefcb66ab14b683)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4aefcb66ab14b683)]
    #[bench::space_run(args = (8usize), setup = setup_native_4aefcb66ab14b683)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4aefcb66ab14b683)]
    #[bench::alternating(args = (10usize), setup = setup_native_4aefcb66ab14b683)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4aefcb66ab14b683)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4aefcb66ab14b683)]
    fn native_4aefcb66ab14b683(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4aefcb66ab14b683"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4aefcb66ab14b683(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4AEFCB66AB14B683,
        GROUP_NAME,
        "count_rust_at_revision_d_4aefcb66ab14b683"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4aefcb66ab14b683)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4aefcb66ab14b683)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4aefcb66ab14b683)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4aefcb66ab14b683)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4aefcb66ab14b683)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4aefcb66ab14b683)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4aefcb66ab14b683)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4aefcb66ab14b683)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4aefcb66ab14b683)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4aefcb66ab14b683)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4aefcb66ab14b683)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4aefcb66ab14b683)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4aefcb66ab14b683)]
    fn rust_4aefcb66ab14b683(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4aefcb66ab14b683"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4aefcb66ab14b683(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4AEFCB66AB14B683,
        GROUP_NAME,
        "count_rust_at_revision_d_4aefcb66ab14b683"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4aefcb66ab14b683)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4aefcb66ab14b683)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4aefcb66ab14b683)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4aefcb66ab14b683)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4aefcb66ab14b683)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4aefcb66ab14b683)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4aefcb66ab14b683)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4aefcb66ab14b683)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4aefcb66ab14b683)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4aefcb66ab14b683)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4aefcb66ab14b683)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4aefcb66ab14b683)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4aefcb66ab14b683)]
    fn reference_4aefcb66ab14b683(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4aefcb66ab14b683"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4d2d34c4268cfeab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4D2D34C4268CFEAB,
        GROUP_NAME,
        "count_java_pattern_4d2d34c4268cfeab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4d2d34c4268cfeab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4d2d34c4268cfeab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4d2d34c4268cfeab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4d2d34c4268cfeab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4d2d34c4268cfeab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4d2d34c4268cfeab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4d2d34c4268cfeab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4d2d34c4268cfeab)]
    #[bench::space_run(args = (8usize), setup = setup_native_4d2d34c4268cfeab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4d2d34c4268cfeab)]
    #[bench::alternating(args = (10usize), setup = setup_native_4d2d34c4268cfeab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4d2d34c4268cfeab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4d2d34c4268cfeab)]
    fn native_4d2d34c4268cfeab(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4d2d34c4268cfeab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4d2d34c4268cfeab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4D2D34C4268CFEAB,
        GROUP_NAME,
        "count_rust_pattern_4d2d34c4268cfeab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4d2d34c4268cfeab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4d2d34c4268cfeab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4d2d34c4268cfeab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4d2d34c4268cfeab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4d2d34c4268cfeab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4d2d34c4268cfeab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4d2d34c4268cfeab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4d2d34c4268cfeab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4d2d34c4268cfeab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4d2d34c4268cfeab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4d2d34c4268cfeab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4d2d34c4268cfeab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4d2d34c4268cfeab)]
    fn rust_4d2d34c4268cfeab(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4d2d34c4268cfeab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4d2d34c4268cfeab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4D2D34C4268CFEAB,
        GROUP_NAME,
        "count_rust_pattern_4d2d34c4268cfeab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4d2d34c4268cfeab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4d2d34c4268cfeab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4d2d34c4268cfeab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4d2d34c4268cfeab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4d2d34c4268cfeab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4d2d34c4268cfeab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4d2d34c4268cfeab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4d2d34c4268cfeab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4d2d34c4268cfeab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4d2d34c4268cfeab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4d2d34c4268cfeab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4d2d34c4268cfeab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4d2d34c4268cfeab)]
    fn reference_4d2d34c4268cfeab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4d2d34c4268cfeab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7104c2d443ceb0df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7104C2D443CEB0DF,
        GROUP_NAME,
        "count_java_pattern_7104c2d443ceb0df"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7104c2d443ceb0df)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7104c2d443ceb0df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7104c2d443ceb0df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7104c2d443ceb0df)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7104c2d443ceb0df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7104c2d443ceb0df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7104c2d443ceb0df)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7104c2d443ceb0df)]
    #[bench::space_run(args = (8usize), setup = setup_native_7104c2d443ceb0df)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7104c2d443ceb0df)]
    #[bench::alternating(args = (10usize), setup = setup_native_7104c2d443ceb0df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7104c2d443ceb0df)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7104c2d443ceb0df)]
    fn native_7104c2d443ceb0df(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7104c2d443ceb0df"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7104c2d443ceb0df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7104C2D443CEB0DF,
        GROUP_NAME,
        "count_rust_pattern_7104c2d443ceb0df"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7104c2d443ceb0df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7104c2d443ceb0df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7104c2d443ceb0df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7104c2d443ceb0df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7104c2d443ceb0df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7104c2d443ceb0df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7104c2d443ceb0df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7104c2d443ceb0df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7104c2d443ceb0df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7104c2d443ceb0df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7104c2d443ceb0df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7104c2d443ceb0df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7104c2d443ceb0df)]
    fn rust_7104c2d443ceb0df(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7104c2d443ceb0df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7104c2d443ceb0df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7104C2D443CEB0DF,
        GROUP_NAME,
        "count_rust_pattern_7104c2d443ceb0df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7104c2d443ceb0df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7104c2d443ceb0df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7104c2d443ceb0df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7104c2d443ceb0df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7104c2d443ceb0df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7104c2d443ceb0df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7104c2d443ceb0df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7104c2d443ceb0df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7104c2d443ceb0df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7104c2d443ceb0df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7104c2d443ceb0df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7104c2d443ceb0df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7104c2d443ceb0df)]
    fn reference_7104c2d443ceb0df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7104c2d443ceb0df"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a86ba2e89d2f4c5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_A86BA2E89D2F4C5D, GROUP_NAME, "count_java_s_a86ba2e89d2f4c5d")]
    #[bench::empty(args = (0usize), setup = setup_native_a86ba2e89d2f4c5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a86ba2e89d2f4c5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a86ba2e89d2f4c5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a86ba2e89d2f4c5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a86ba2e89d2f4c5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a86ba2e89d2f4c5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a86ba2e89d2f4c5d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a86ba2e89d2f4c5d)]
    #[bench::space_run(args = (8usize), setup = setup_native_a86ba2e89d2f4c5d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a86ba2e89d2f4c5d)]
    #[bench::alternating(args = (10usize), setup = setup_native_a86ba2e89d2f4c5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a86ba2e89d2f4c5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a86ba2e89d2f4c5d)]
    fn native_a86ba2e89d2f4c5d(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a86ba2e89d2f4c5d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a86ba2e89d2f4c5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A86BA2E89D2F4C5D, GROUP_NAME, "count_rust_s_a86ba2e89d2f4c5d")]
    #[bench::empty(args = (0usize), setup = setup_rust_a86ba2e89d2f4c5d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a86ba2e89d2f4c5d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a86ba2e89d2f4c5d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a86ba2e89d2f4c5d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a86ba2e89d2f4c5d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a86ba2e89d2f4c5d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a86ba2e89d2f4c5d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a86ba2e89d2f4c5d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a86ba2e89d2f4c5d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a86ba2e89d2f4c5d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a86ba2e89d2f4c5d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a86ba2e89d2f4c5d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a86ba2e89d2f4c5d)]
    fn rust_a86ba2e89d2f4c5d(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a86ba2e89d2f4c5d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a86ba2e89d2f4c5d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A86BA2E89D2F4C5D,
        GROUP_NAME,
        "count_rust_s_a86ba2e89d2f4c5d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a86ba2e89d2f4c5d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a86ba2e89d2f4c5d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a86ba2e89d2f4c5d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a86ba2e89d2f4c5d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a86ba2e89d2f4c5d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a86ba2e89d2f4c5d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a86ba2e89d2f4c5d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a86ba2e89d2f4c5d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a86ba2e89d2f4c5d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a86ba2e89d2f4c5d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a86ba2e89d2f4c5d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a86ba2e89d2f4c5d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a86ba2e89d2f4c5d)]
    fn reference_a86ba2e89d2f4c5d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a86ba2e89d2f4c5d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad29d4cd1573c586(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD29D4CD1573C586,
        GROUP_NAME,
        "count_rust_pattern_ad29d4cd1573c586"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad29d4cd1573c586)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad29d4cd1573c586)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad29d4cd1573c586)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad29d4cd1573c586)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad29d4cd1573c586)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad29d4cd1573c586)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad29d4cd1573c586)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad29d4cd1573c586)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad29d4cd1573c586)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad29d4cd1573c586)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad29d4cd1573c586)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad29d4cd1573c586)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad29d4cd1573c586)]
    fn rust_ad29d4cd1573c586(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad29d4cd1573c586"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad29d4cd1573c586(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD29D4CD1573C586,
        GROUP_NAME,
        "count_rust_pattern_ad29d4cd1573c586"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad29d4cd1573c586)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad29d4cd1573c586)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad29d4cd1573c586)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad29d4cd1573c586)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad29d4cd1573c586)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad29d4cd1573c586)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad29d4cd1573c586)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad29d4cd1573c586)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad29d4cd1573c586)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad29d4cd1573c586)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad29d4cd1573c586)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad29d4cd1573c586)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad29d4cd1573c586)]
    fn reference_ad29d4cd1573c586(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad29d4cd1573c586"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c417b162de88afae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C417B162DE88AFAE,
        GROUP_NAME,
        "count_rust_pattern_c417b162de88afae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c417b162de88afae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c417b162de88afae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c417b162de88afae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c417b162de88afae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c417b162de88afae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c417b162de88afae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c417b162de88afae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c417b162de88afae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c417b162de88afae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c417b162de88afae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c417b162de88afae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c417b162de88afae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c417b162de88afae)]
    fn rust_c417b162de88afae(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c417b162de88afae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c417b162de88afae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C417B162DE88AFAE,
        GROUP_NAME,
        "count_rust_pattern_c417b162de88afae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c417b162de88afae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c417b162de88afae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c417b162de88afae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c417b162de88afae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c417b162de88afae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c417b162de88afae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c417b162de88afae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c417b162de88afae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c417b162de88afae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c417b162de88afae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c417b162de88afae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c417b162de88afae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c417b162de88afae)]
    fn reference_c417b162de88afae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c417b162de88afae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cc1fb7eb8b25ead2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CC1FB7EB8B25EAD2,
        GROUP_NAME,
        "count_java_external_at_revision_d_cc1fb7eb8b25ead2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cc1fb7eb8b25ead2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cc1fb7eb8b25ead2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cc1fb7eb8b25ead2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cc1fb7eb8b25ead2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cc1fb7eb8b25ead2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cc1fb7eb8b25ead2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cc1fb7eb8b25ead2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cc1fb7eb8b25ead2)]
    #[bench::space_run(args = (8usize), setup = setup_native_cc1fb7eb8b25ead2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cc1fb7eb8b25ead2)]
    #[bench::alternating(args = (10usize), setup = setup_native_cc1fb7eb8b25ead2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cc1fb7eb8b25ead2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cc1fb7eb8b25ead2)]
    fn native_cc1fb7eb8b25ead2(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cc1fb7eb8b25ead2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc1fb7eb8b25ead2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC1FB7EB8B25EAD2,
        GROUP_NAME,
        "count_rust_external_at_revision_d_cc1fb7eb8b25ead2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc1fb7eb8b25ead2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc1fb7eb8b25ead2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc1fb7eb8b25ead2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc1fb7eb8b25ead2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc1fb7eb8b25ead2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc1fb7eb8b25ead2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc1fb7eb8b25ead2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc1fb7eb8b25ead2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc1fb7eb8b25ead2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc1fb7eb8b25ead2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc1fb7eb8b25ead2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc1fb7eb8b25ead2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc1fb7eb8b25ead2)]
    fn rust_cc1fb7eb8b25ead2(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc1fb7eb8b25ead2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc1fb7eb8b25ead2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC1FB7EB8B25EAD2,
        GROUP_NAME,
        "count_rust_external_at_revision_d_cc1fb7eb8b25ead2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc1fb7eb8b25ead2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc1fb7eb8b25ead2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc1fb7eb8b25ead2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc1fb7eb8b25ead2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc1fb7eb8b25ead2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc1fb7eb8b25ead2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc1fb7eb8b25ead2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc1fb7eb8b25ead2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc1fb7eb8b25ead2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc1fb7eb8b25ead2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc1fb7eb8b25ead2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc1fb7eb8b25ead2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc1fb7eb8b25ead2)]
    fn reference_cc1fb7eb8b25ead2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc1fb7eb8b25ead2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f2ef7536c7530c0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F2EF7536C7530C0C,
        GROUP_NAME,
        "count_rust_pattern_f2ef7536c7530c0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f2ef7536c7530c0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f2ef7536c7530c0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f2ef7536c7530c0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f2ef7536c7530c0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f2ef7536c7530c0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f2ef7536c7530c0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f2ef7536c7530c0c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f2ef7536c7530c0c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f2ef7536c7530c0c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f2ef7536c7530c0c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f2ef7536c7530c0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f2ef7536c7530c0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f2ef7536c7530c0c)]
    fn rust_f2ef7536c7530c0c(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f2ef7536c7530c0c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f2ef7536c7530c0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F2EF7536C7530C0C,
        GROUP_NAME,
        "count_rust_pattern_f2ef7536c7530c0c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f2ef7536c7530c0c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f2ef7536c7530c0c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f2ef7536c7530c0c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f2ef7536c7530c0c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f2ef7536c7530c0c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f2ef7536c7530c0c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f2ef7536c7530c0c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f2ef7536c7530c0c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f2ef7536c7530c0c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f2ef7536c7530c0c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f2ef7536c7530c0c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f2ef7536c7530c0c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f2ef7536c7530c0c)]
    fn reference_f2ef7536c7530c0c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f2ef7536c7530c0c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f542fcd030ad2901(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F542FCD030AD2901,
        GROUP_NAME,
        "count_java_checked_out_external_at_f542fcd030ad2901"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f542fcd030ad2901)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f542fcd030ad2901)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f542fcd030ad2901)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f542fcd030ad2901)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f542fcd030ad2901)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f542fcd030ad2901)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f542fcd030ad2901)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f542fcd030ad2901)]
    #[bench::space_run(args = (8usize), setup = setup_native_f542fcd030ad2901)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f542fcd030ad2901)]
    #[bench::alternating(args = (10usize), setup = setup_native_f542fcd030ad2901)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f542fcd030ad2901)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f542fcd030ad2901)]
    fn native_f542fcd030ad2901(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f542fcd030ad2901"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f542fcd030ad2901(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F542FCD030AD2901,
        GROUP_NAME,
        "count_rust_checked_out_external_at_f542fcd030ad2901"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f542fcd030ad2901)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f542fcd030ad2901)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f542fcd030ad2901)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f542fcd030ad2901)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f542fcd030ad2901)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f542fcd030ad2901)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f542fcd030ad2901)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f542fcd030ad2901)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f542fcd030ad2901)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f542fcd030ad2901)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f542fcd030ad2901)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f542fcd030ad2901)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f542fcd030ad2901)]
    fn rust_f542fcd030ad2901(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f542fcd030ad2901"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f542fcd030ad2901(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F542FCD030AD2901,
        GROUP_NAME,
        "count_rust_checked_out_external_at_f542fcd030ad2901"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f542fcd030ad2901)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f542fcd030ad2901)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f542fcd030ad2901)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f542fcd030ad2901)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f542fcd030ad2901)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f542fcd030ad2901)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f542fcd030ad2901)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f542fcd030ad2901)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f542fcd030ad2901)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f542fcd030ad2901)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f542fcd030ad2901)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f542fcd030ad2901)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f542fcd030ad2901)]
    fn reference_f542fcd030ad2901(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f542fcd030ad2901"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8d9a80a349054613(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8D9A80A349054613,
        GROUP_NAME,
        "count_java_p_d_4_d_8d9a80a349054613"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8d9a80a349054613)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8d9a80a349054613)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8d9a80a349054613)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8d9a80a349054613)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8d9a80a349054613)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8d9a80a349054613)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8d9a80a349054613)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8d9a80a349054613)]
    #[bench::space_run(args = (8usize), setup = setup_native_8d9a80a349054613)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8d9a80a349054613)]
    #[bench::alternating(args = (10usize), setup = setup_native_8d9a80a349054613)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8d9a80a349054613)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8d9a80a349054613)]
    fn native_8d9a80a349054613(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8d9a80a349054613"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d9a80a349054613(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8D9A80A349054613,
        GROUP_NAME,
        "count_rust_p_d_4_d_8d9a80a349054613"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8d9a80a349054613)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d9a80a349054613)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d9a80a349054613)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d9a80a349054613)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d9a80a349054613)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d9a80a349054613)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d9a80a349054613)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d9a80a349054613)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d9a80a349054613)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d9a80a349054613)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d9a80a349054613)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d9a80a349054613)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d9a80a349054613)]
    fn rust_8d9a80a349054613(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d9a80a349054613"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d9a80a349054613(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D9A80A349054613,
        GROUP_NAME,
        "count_rust_p_d_4_d_8d9a80a349054613"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d9a80a349054613)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d9a80a349054613)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d9a80a349054613)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d9a80a349054613)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d9a80a349054613)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d9a80a349054613)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d9a80a349054613)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d9a80a349054613)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d9a80a349054613)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d9a80a349054613)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d9a80a349054613)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d9a80a349054613)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d9a80a349054613)]
    fn reference_8d9a80a349054613(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d9a80a349054613"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0f0abb4767ecc5e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0F0ABB4767ECC5E3,
        GROUP_NAME,
        "count_java_bitfield_d_1_4_0f0abb4767ecc5e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0f0abb4767ecc5e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0f0abb4767ecc5e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0f0abb4767ecc5e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0f0abb4767ecc5e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0f0abb4767ecc5e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0f0abb4767ecc5e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0f0abb4767ecc5e3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0f0abb4767ecc5e3)]
    #[bench::space_run(args = (8usize), setup = setup_native_0f0abb4767ecc5e3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0f0abb4767ecc5e3)]
    #[bench::alternating(args = (10usize), setup = setup_native_0f0abb4767ecc5e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0f0abb4767ecc5e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0f0abb4767ecc5e3)]
    fn native_0f0abb4767ecc5e3(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0f0abb4767ecc5e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f0abb4767ecc5e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F0ABB4767ECC5E3,
        GROUP_NAME,
        "count_rust_bitfield_d_1_4_0f0abb4767ecc5e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f0abb4767ecc5e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f0abb4767ecc5e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f0abb4767ecc5e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f0abb4767ecc5e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f0abb4767ecc5e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f0abb4767ecc5e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f0abb4767ecc5e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f0abb4767ecc5e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f0abb4767ecc5e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f0abb4767ecc5e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f0abb4767ecc5e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f0abb4767ecc5e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f0abb4767ecc5e3)]
    fn rust_0f0abb4767ecc5e3(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f0abb4767ecc5e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f0abb4767ecc5e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F0ABB4767ECC5E3,
        GROUP_NAME,
        "count_rust_bitfield_d_1_4_0f0abb4767ecc5e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f0abb4767ecc5e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f0abb4767ecc5e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f0abb4767ecc5e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f0abb4767ecc5e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f0abb4767ecc5e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f0abb4767ecc5e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f0abb4767ecc5e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f0abb4767ecc5e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f0abb4767ecc5e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f0abb4767ecc5e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f0abb4767ecc5e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f0abb4767ecc5e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f0abb4767ecc5e3)]
    fn reference_0f0abb4767ecc5e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f0abb4767ecc5e3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5fbbd6f088cdffc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5FBBD6F088CDFFC1,
        GROUP_NAME,
        "count_java_pattern_5fbbd6f088cdffc1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5fbbd6f088cdffc1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5fbbd6f088cdffc1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5fbbd6f088cdffc1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5fbbd6f088cdffc1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5fbbd6f088cdffc1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5fbbd6f088cdffc1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5fbbd6f088cdffc1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5fbbd6f088cdffc1)]
    #[bench::space_run(args = (8usize), setup = setup_native_5fbbd6f088cdffc1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5fbbd6f088cdffc1)]
    #[bench::alternating(args = (10usize), setup = setup_native_5fbbd6f088cdffc1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5fbbd6f088cdffc1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5fbbd6f088cdffc1)]
    fn native_5fbbd6f088cdffc1(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5fbbd6f088cdffc1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5fbbd6f088cdffc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5FBBD6F088CDFFC1,
        GROUP_NAME,
        "count_rust_pattern_5fbbd6f088cdffc1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5fbbd6f088cdffc1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5fbbd6f088cdffc1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5fbbd6f088cdffc1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5fbbd6f088cdffc1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5fbbd6f088cdffc1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5fbbd6f088cdffc1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5fbbd6f088cdffc1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5fbbd6f088cdffc1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5fbbd6f088cdffc1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5fbbd6f088cdffc1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5fbbd6f088cdffc1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5fbbd6f088cdffc1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5fbbd6f088cdffc1)]
    fn rust_5fbbd6f088cdffc1(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5fbbd6f088cdffc1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5fbbd6f088cdffc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5FBBD6F088CDFFC1,
        GROUP_NAME,
        "count_rust_pattern_5fbbd6f088cdffc1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5fbbd6f088cdffc1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5fbbd6f088cdffc1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5fbbd6f088cdffc1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5fbbd6f088cdffc1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5fbbd6f088cdffc1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5fbbd6f088cdffc1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5fbbd6f088cdffc1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5fbbd6f088cdffc1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5fbbd6f088cdffc1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5fbbd6f088cdffc1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5fbbd6f088cdffc1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5fbbd6f088cdffc1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5fbbd6f088cdffc1)]
    fn reference_5fbbd6f088cdffc1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5fbbd6f088cdffc1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_63ef4014b02c29af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_63EF4014B02C29AF,
        GROUP_NAME,
        "count_java_pattern_63ef4014b02c29af"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_63ef4014b02c29af)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_63ef4014b02c29af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_63ef4014b02c29af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_63ef4014b02c29af)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_63ef4014b02c29af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_63ef4014b02c29af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_63ef4014b02c29af)]
    #[bench::zero_run(args = (7usize), setup = setup_native_63ef4014b02c29af)]
    #[bench::space_run(args = (8usize), setup = setup_native_63ef4014b02c29af)]
    #[bench::newline_run(args = (9usize), setup = setup_native_63ef4014b02c29af)]
    #[bench::alternating(args = (10usize), setup = setup_native_63ef4014b02c29af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_63ef4014b02c29af)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_63ef4014b02c29af)]
    fn native_63ef4014b02c29af(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_63ef4014b02c29af"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63ef4014b02c29af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_63EF4014B02C29AF,
        GROUP_NAME,
        "count_rust_pattern_63ef4014b02c29af"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_63ef4014b02c29af)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63ef4014b02c29af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63ef4014b02c29af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63ef4014b02c29af)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63ef4014b02c29af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63ef4014b02c29af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63ef4014b02c29af)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63ef4014b02c29af)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63ef4014b02c29af)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63ef4014b02c29af)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63ef4014b02c29af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63ef4014b02c29af)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63ef4014b02c29af)]
    fn rust_63ef4014b02c29af(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63ef4014b02c29af"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63ef4014b02c29af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63EF4014B02C29AF,
        GROUP_NAME,
        "count_rust_pattern_63ef4014b02c29af"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63ef4014b02c29af)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63ef4014b02c29af)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63ef4014b02c29af)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63ef4014b02c29af)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63ef4014b02c29af)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63ef4014b02c29af)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63ef4014b02c29af)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63ef4014b02c29af)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63ef4014b02c29af)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63ef4014b02c29af)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63ef4014b02c29af)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63ef4014b02c29af)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63ef4014b02c29af)]
    fn reference_63ef4014b02c29af(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63ef4014b02c29af"
        );
        std::hint::black_box(result)
    }
    fn setup_native_85fb62ae98065991(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_85FB62AE98065991, GROUP_NAME, "count_java_l_85fb62ae98065991")]
    #[bench::empty(args = (0usize), setup = setup_native_85fb62ae98065991)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_85fb62ae98065991)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_85fb62ae98065991)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_85fb62ae98065991)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_85fb62ae98065991)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_85fb62ae98065991)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_85fb62ae98065991)]
    #[bench::zero_run(args = (7usize), setup = setup_native_85fb62ae98065991)]
    #[bench::space_run(args = (8usize), setup = setup_native_85fb62ae98065991)]
    #[bench::newline_run(args = (9usize), setup = setup_native_85fb62ae98065991)]
    #[bench::alternating(args = (10usize), setup = setup_native_85fb62ae98065991)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_85fb62ae98065991)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_85fb62ae98065991)]
    fn native_85fb62ae98065991(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_85fb62ae98065991"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85fb62ae98065991(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_85FB62AE98065991, GROUP_NAME, "count_rust_l_85fb62ae98065991")]
    #[bench::empty(args = (0usize), setup = setup_rust_85fb62ae98065991)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85fb62ae98065991)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85fb62ae98065991)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85fb62ae98065991)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85fb62ae98065991)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85fb62ae98065991)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85fb62ae98065991)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85fb62ae98065991)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85fb62ae98065991)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85fb62ae98065991)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85fb62ae98065991)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85fb62ae98065991)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85fb62ae98065991)]
    fn rust_85fb62ae98065991(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85fb62ae98065991"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85fb62ae98065991(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85FB62AE98065991,
        GROUP_NAME,
        "count_rust_l_85fb62ae98065991"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85fb62ae98065991)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85fb62ae98065991)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85fb62ae98065991)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85fb62ae98065991)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85fb62ae98065991)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85fb62ae98065991)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85fb62ae98065991)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85fb62ae98065991)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85fb62ae98065991)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85fb62ae98065991)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85fb62ae98065991)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85fb62ae98065991)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85fb62ae98065991)]
    fn reference_85fb62ae98065991(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85fb62ae98065991"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fde21e8ef4b85a93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FDE21E8EF4B85A93,
        GROUP_NAME,
        "count_java_pattern_fde21e8ef4b85a93"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fde21e8ef4b85a93)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fde21e8ef4b85a93)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fde21e8ef4b85a93)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fde21e8ef4b85a93)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fde21e8ef4b85a93)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fde21e8ef4b85a93)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fde21e8ef4b85a93)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fde21e8ef4b85a93)]
    #[bench::space_run(args = (8usize), setup = setup_native_fde21e8ef4b85a93)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fde21e8ef4b85a93)]
    #[bench::alternating(args = (10usize), setup = setup_native_fde21e8ef4b85a93)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fde21e8ef4b85a93)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fde21e8ef4b85a93)]
    fn native_fde21e8ef4b85a93(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fde21e8ef4b85a93"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fde21e8ef4b85a93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FDE21E8EF4B85A93,
        GROUP_NAME,
        "count_rust_pattern_fde21e8ef4b85a93"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fde21e8ef4b85a93)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fde21e8ef4b85a93)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fde21e8ef4b85a93)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fde21e8ef4b85a93)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fde21e8ef4b85a93)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fde21e8ef4b85a93)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fde21e8ef4b85a93)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fde21e8ef4b85a93)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fde21e8ef4b85a93)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fde21e8ef4b85a93)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fde21e8ef4b85a93)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fde21e8ef4b85a93)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fde21e8ef4b85a93)]
    fn rust_fde21e8ef4b85a93(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fde21e8ef4b85a93"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fde21e8ef4b85a93(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FDE21E8EF4B85A93,
        GROUP_NAME,
        "count_rust_pattern_fde21e8ef4b85a93"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fde21e8ef4b85a93)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fde21e8ef4b85a93)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fde21e8ef4b85a93)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fde21e8ef4b85a93)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fde21e8ef4b85a93)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fde21e8ef4b85a93)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fde21e8ef4b85a93)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fde21e8ef4b85a93)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fde21e8ef4b85a93)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fde21e8ef4b85a93)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fde21e8ef4b85a93)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fde21e8ef4b85a93)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fde21e8ef4b85a93)]
    fn reference_fde21e8ef4b85a93(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fde21e8ef4b85a93"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b04c481b955a7060(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B04C481B955A7060,
        GROUP_NAME,
        "count_java_pattern_b04c481b955a7060"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b04c481b955a7060)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b04c481b955a7060)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b04c481b955a7060)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b04c481b955a7060)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b04c481b955a7060)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b04c481b955a7060)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b04c481b955a7060)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b04c481b955a7060)]
    #[bench::space_run(args = (8usize), setup = setup_native_b04c481b955a7060)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b04c481b955a7060)]
    #[bench::alternating(args = (10usize), setup = setup_native_b04c481b955a7060)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b04c481b955a7060)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b04c481b955a7060)]
    fn native_b04c481b955a7060(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b04c481b955a7060"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b04c481b955a7060(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B04C481B955A7060,
        GROUP_NAME,
        "count_rust_pattern_b04c481b955a7060"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b04c481b955a7060)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b04c481b955a7060)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b04c481b955a7060)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b04c481b955a7060)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b04c481b955a7060)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b04c481b955a7060)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b04c481b955a7060)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b04c481b955a7060)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b04c481b955a7060)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b04c481b955a7060)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b04c481b955a7060)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b04c481b955a7060)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b04c481b955a7060)]
    fn rust_b04c481b955a7060(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b04c481b955a7060"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b04c481b955a7060(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B04C481B955A7060,
        GROUP_NAME,
        "count_rust_pattern_b04c481b955a7060"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b04c481b955a7060)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b04c481b955a7060)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b04c481b955a7060)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b04c481b955a7060)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b04c481b955a7060)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b04c481b955a7060)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b04c481b955a7060)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b04c481b955a7060)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b04c481b955a7060)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b04c481b955a7060)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b04c481b955a7060)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b04c481b955a7060)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b04c481b955a7060)]
    fn reference_b04c481b955a7060(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b04c481b955a7060"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d94468f24410e22b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D94468F24410E22B,
        GROUP_NAME,
        "count_java_authentication_realm_s_d94468f24410e22b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d94468f24410e22b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d94468f24410e22b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d94468f24410e22b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d94468f24410e22b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d94468f24410e22b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d94468f24410e22b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d94468f24410e22b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d94468f24410e22b)]
    #[bench::space_run(args = (8usize), setup = setup_native_d94468f24410e22b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d94468f24410e22b)]
    #[bench::alternating(args = (10usize), setup = setup_native_d94468f24410e22b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d94468f24410e22b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d94468f24410e22b)]
    fn native_d94468f24410e22b(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d94468f24410e22b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d94468f24410e22b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D94468F24410E22B,
        GROUP_NAME,
        "count_rust_authentication_realm_s_d94468f24410e22b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d94468f24410e22b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d94468f24410e22b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d94468f24410e22b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d94468f24410e22b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d94468f24410e22b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d94468f24410e22b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d94468f24410e22b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d94468f24410e22b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d94468f24410e22b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d94468f24410e22b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d94468f24410e22b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d94468f24410e22b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d94468f24410e22b)]
    fn rust_d94468f24410e22b(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d94468f24410e22b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d94468f24410e22b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D94468F24410E22B,
        GROUP_NAME,
        "count_rust_authentication_realm_s_d94468f24410e22b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d94468f24410e22b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d94468f24410e22b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d94468f24410e22b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d94468f24410e22b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d94468f24410e22b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d94468f24410e22b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d94468f24410e22b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d94468f24410e22b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d94468f24410e22b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d94468f24410e22b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d94468f24410e22b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d94468f24410e22b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d94468f24410e22b)]
    fn reference_d94468f24410e22b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d94468f24410e22b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fe125d6c551059bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FE125D6C551059BB,
        GROUP_NAME,
        "count_java_users_w_fe125d6c551059bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fe125d6c551059bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fe125d6c551059bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fe125d6c551059bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fe125d6c551059bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fe125d6c551059bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fe125d6c551059bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fe125d6c551059bb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fe125d6c551059bb)]
    #[bench::space_run(args = (8usize), setup = setup_native_fe125d6c551059bb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fe125d6c551059bb)]
    #[bench::alternating(args = (10usize), setup = setup_native_fe125d6c551059bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fe125d6c551059bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fe125d6c551059bb)]
    fn native_fe125d6c551059bb(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fe125d6c551059bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe125d6c551059bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FE125D6C551059BB,
        GROUP_NAME,
        "count_rust_users_w_fe125d6c551059bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fe125d6c551059bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe125d6c551059bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe125d6c551059bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe125d6c551059bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe125d6c551059bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe125d6c551059bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe125d6c551059bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe125d6c551059bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe125d6c551059bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe125d6c551059bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe125d6c551059bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe125d6c551059bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe125d6c551059bb)]
    fn rust_fe125d6c551059bb(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe125d6c551059bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe125d6c551059bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE125D6C551059BB,
        GROUP_NAME,
        "count_rust_users_w_fe125d6c551059bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe125d6c551059bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe125d6c551059bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe125d6c551059bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe125d6c551059bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe125d6c551059bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe125d6c551059bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe125d6c551059bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe125d6c551059bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe125d6c551059bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe125d6c551059bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe125d6c551059bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe125d6c551059bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe125d6c551059bb)]
    fn reference_fe125d6c551059bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe125d6c551059bb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e8a722c3fd960b4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E8A722C3FD960B4D,
        GROUP_NAME,
        "count_java_tat_d_e8a722c3fd960b4d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e8a722c3fd960b4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e8a722c3fd960b4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e8a722c3fd960b4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e8a722c3fd960b4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e8a722c3fd960b4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e8a722c3fd960b4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e8a722c3fd960b4d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e8a722c3fd960b4d)]
    #[bench::space_run(args = (8usize), setup = setup_native_e8a722c3fd960b4d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e8a722c3fd960b4d)]
    #[bench::alternating(args = (10usize), setup = setup_native_e8a722c3fd960b4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e8a722c3fd960b4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e8a722c3fd960b4d)]
    fn native_e8a722c3fd960b4d(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e8a722c3fd960b4d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e8a722c3fd960b4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E8A722C3FD960B4D, GROUP_NAME, "count_rust_tat_d_e8a722c3fd960b4d")]
    #[bench::empty(args = (0usize), setup = setup_rust_e8a722c3fd960b4d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e8a722c3fd960b4d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e8a722c3fd960b4d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e8a722c3fd960b4d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e8a722c3fd960b4d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e8a722c3fd960b4d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e8a722c3fd960b4d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e8a722c3fd960b4d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e8a722c3fd960b4d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e8a722c3fd960b4d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e8a722c3fd960b4d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e8a722c3fd960b4d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e8a722c3fd960b4d)]
    fn rust_e8a722c3fd960b4d(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e8a722c3fd960b4d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e8a722c3fd960b4d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E8A722C3FD960B4D,
        GROUP_NAME,
        "count_rust_tat_d_e8a722c3fd960b4d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e8a722c3fd960b4d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e8a722c3fd960b4d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e8a722c3fd960b4d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e8a722c3fd960b4d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e8a722c3fd960b4d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e8a722c3fd960b4d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e8a722c3fd960b4d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e8a722c3fd960b4d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e8a722c3fd960b4d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e8a722c3fd960b4d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e8a722c3fd960b4d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e8a722c3fd960b4d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e8a722c3fd960b4d)]
    fn reference_e8a722c3fd960b4d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e8a722c3fd960b4d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1caa7d3db47d21ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1CAA7D3DB47D21EE,
        GROUP_NAME,
        "count_rust_pattern_1caa7d3db47d21ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1caa7d3db47d21ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1caa7d3db47d21ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1caa7d3db47d21ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1caa7d3db47d21ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1caa7d3db47d21ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1caa7d3db47d21ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1caa7d3db47d21ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1caa7d3db47d21ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1caa7d3db47d21ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1caa7d3db47d21ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1caa7d3db47d21ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1caa7d3db47d21ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1caa7d3db47d21ee)]
    fn rust_1caa7d3db47d21ee(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1caa7d3db47d21ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1caa7d3db47d21ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1CAA7D3DB47D21EE,
        GROUP_NAME,
        "count_rust_pattern_1caa7d3db47d21ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1caa7d3db47d21ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1caa7d3db47d21ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1caa7d3db47d21ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1caa7d3db47d21ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1caa7d3db47d21ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1caa7d3db47d21ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1caa7d3db47d21ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1caa7d3db47d21ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1caa7d3db47d21ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1caa7d3db47d21ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1caa7d3db47d21ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1caa7d3db47d21ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1caa7d3db47d21ee)]
    fn reference_1caa7d3db47d21ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1caa7d3db47d21ee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4e4f6a8246d19aff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4E4F6A8246D19AFF,
        GROUP_NAME,
        "count_java_begin_4e4f6a8246d19aff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4e4f6a8246d19aff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4e4f6a8246d19aff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4e4f6a8246d19aff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4e4f6a8246d19aff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4e4f6a8246d19aff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4e4f6a8246d19aff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4e4f6a8246d19aff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4e4f6a8246d19aff)]
    #[bench::space_run(args = (8usize), setup = setup_native_4e4f6a8246d19aff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4e4f6a8246d19aff)]
    #[bench::alternating(args = (10usize), setup = setup_native_4e4f6a8246d19aff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4e4f6a8246d19aff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4e4f6a8246d19aff)]
    fn native_4e4f6a8246d19aff(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4e4f6a8246d19aff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e4f6a8246d19aff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4E4F6A8246D19AFF, GROUP_NAME, "count_rust_begin_4e4f6a8246d19aff")]
    #[bench::empty(args = (0usize), setup = setup_rust_4e4f6a8246d19aff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e4f6a8246d19aff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e4f6a8246d19aff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e4f6a8246d19aff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e4f6a8246d19aff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e4f6a8246d19aff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e4f6a8246d19aff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e4f6a8246d19aff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e4f6a8246d19aff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e4f6a8246d19aff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e4f6a8246d19aff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e4f6a8246d19aff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e4f6a8246d19aff)]
    fn rust_4e4f6a8246d19aff(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e4f6a8246d19aff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e4f6a8246d19aff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E4F6A8246D19AFF,
        GROUP_NAME,
        "count_rust_begin_4e4f6a8246d19aff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e4f6a8246d19aff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e4f6a8246d19aff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e4f6a8246d19aff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e4f6a8246d19aff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e4f6a8246d19aff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e4f6a8246d19aff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e4f6a8246d19aff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e4f6a8246d19aff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e4f6a8246d19aff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e4f6a8246d19aff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e4f6a8246d19aff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e4f6a8246d19aff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e4f6a8246d19aff)]
    fn reference_4e4f6a8246d19aff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e4f6a8246d19aff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5292ae21c9d131fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_5292AE21C9D131FA, GROUP_NAME, "count_java_s_5292ae21c9d131fa")]
    #[bench::empty(args = (0usize), setup = setup_native_5292ae21c9d131fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5292ae21c9d131fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5292ae21c9d131fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5292ae21c9d131fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5292ae21c9d131fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5292ae21c9d131fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5292ae21c9d131fa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5292ae21c9d131fa)]
    #[bench::space_run(args = (8usize), setup = setup_native_5292ae21c9d131fa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5292ae21c9d131fa)]
    #[bench::alternating(args = (10usize), setup = setup_native_5292ae21c9d131fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5292ae21c9d131fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5292ae21c9d131fa)]
    fn native_5292ae21c9d131fa(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5292ae21c9d131fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5292ae21c9d131fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5292AE21C9D131FA, GROUP_NAME, "count_rust_s_5292ae21c9d131fa")]
    #[bench::empty(args = (0usize), setup = setup_rust_5292ae21c9d131fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5292ae21c9d131fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5292ae21c9d131fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5292ae21c9d131fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5292ae21c9d131fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5292ae21c9d131fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5292ae21c9d131fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5292ae21c9d131fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5292ae21c9d131fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5292ae21c9d131fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5292ae21c9d131fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5292ae21c9d131fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5292ae21c9d131fa)]
    fn rust_5292ae21c9d131fa(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5292ae21c9d131fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5292ae21c9d131fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5292AE21C9D131FA,
        GROUP_NAME,
        "count_rust_s_5292ae21c9d131fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5292ae21c9d131fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5292ae21c9d131fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5292ae21c9d131fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5292ae21c9d131fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5292ae21c9d131fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5292ae21c9d131fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5292ae21c9d131fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5292ae21c9d131fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5292ae21c9d131fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5292ae21c9d131fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5292ae21c9d131fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5292ae21c9d131fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5292ae21c9d131fa)]
    fn reference_5292ae21c9d131fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5292ae21c9d131fa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_81666275867fc808(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_81666275867FC808, GROUP_NAME, "count_java_end_81666275867fc808")]
    #[bench::empty(args = (0usize), setup = setup_native_81666275867fc808)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_81666275867fc808)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_81666275867fc808)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_81666275867fc808)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_81666275867fc808)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_81666275867fc808)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_81666275867fc808)]
    #[bench::zero_run(args = (7usize), setup = setup_native_81666275867fc808)]
    #[bench::space_run(args = (8usize), setup = setup_native_81666275867fc808)]
    #[bench::newline_run(args = (9usize), setup = setup_native_81666275867fc808)]
    #[bench::alternating(args = (10usize), setup = setup_native_81666275867fc808)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_81666275867fc808)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_81666275867fc808)]
    fn native_81666275867fc808(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_81666275867fc808"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_81666275867fc808(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_81666275867FC808, GROUP_NAME, "count_rust_end_81666275867fc808")]
    #[bench::empty(args = (0usize), setup = setup_rust_81666275867fc808)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_81666275867fc808)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_81666275867fc808)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_81666275867fc808)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_81666275867fc808)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_81666275867fc808)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_81666275867fc808)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_81666275867fc808)]
    #[bench::space_run(args = (8usize), setup = setup_rust_81666275867fc808)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_81666275867fc808)]
    #[bench::alternating(args = (10usize), setup = setup_rust_81666275867fc808)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_81666275867fc808)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_81666275867fc808)]
    fn rust_81666275867fc808(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_81666275867fc808"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_81666275867fc808(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_81666275867FC808,
        GROUP_NAME,
        "count_rust_end_81666275867fc808"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_81666275867fc808)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_81666275867fc808)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_81666275867fc808)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_81666275867fc808)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_81666275867fc808)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_81666275867fc808)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_81666275867fc808)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_81666275867fc808)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_81666275867fc808)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_81666275867fc808)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_81666275867fc808)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_81666275867fc808)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_81666275867fc808)]
    fn reference_81666275867fc808(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_81666275867fc808"
        );
        std::hint::black_box(result)
    }
    fn setup_native_87f04faf8faac9cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_87F04FAF8FAAC9CB,
        GROUP_NAME,
        "count_java_string_string_87f04faf8faac9cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_87f04faf8faac9cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_87f04faf8faac9cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_87f04faf8faac9cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_87f04faf8faac9cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_87f04faf8faac9cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_87f04faf8faac9cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_87f04faf8faac9cb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_87f04faf8faac9cb)]
    #[bench::space_run(args = (8usize), setup = setup_native_87f04faf8faac9cb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_87f04faf8faac9cb)]
    #[bench::alternating(args = (10usize), setup = setup_native_87f04faf8faac9cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_87f04faf8faac9cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_87f04faf8faac9cb)]
    fn native_87f04faf8faac9cb(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_87f04faf8faac9cb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_87f04faf8faac9cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_87F04FAF8FAAC9CB,
        GROUP_NAME,
        "count_rust_string_string_87f04faf8faac9cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_87f04faf8faac9cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_87f04faf8faac9cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_87f04faf8faac9cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_87f04faf8faac9cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_87f04faf8faac9cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_87f04faf8faac9cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_87f04faf8faac9cb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_87f04faf8faac9cb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_87f04faf8faac9cb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_87f04faf8faac9cb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_87f04faf8faac9cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_87f04faf8faac9cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_87f04faf8faac9cb)]
    fn rust_87f04faf8faac9cb(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_87f04faf8faac9cb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_87f04faf8faac9cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_87F04FAF8FAAC9CB,
        GROUP_NAME,
        "count_rust_string_string_87f04faf8faac9cb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_87f04faf8faac9cb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_87f04faf8faac9cb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_87f04faf8faac9cb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_87f04faf8faac9cb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_87f04faf8faac9cb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_87f04faf8faac9cb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_87f04faf8faac9cb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_87f04faf8faac9cb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_87f04faf8faac9cb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_87f04faf8faac9cb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_87f04faf8faac9cb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_87f04faf8faac9cb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_87f04faf8faac9cb)]
    fn reference_87f04faf8faac9cb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_87f04faf8faac9cb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98a0b93dff662d07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98A0B93DFF662D07,
        GROUP_NAME,
        "count_rust_pattern_98a0b93dff662d07"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98a0b93dff662d07)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98a0b93dff662d07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98a0b93dff662d07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98a0b93dff662d07)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98a0b93dff662d07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98a0b93dff662d07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98a0b93dff662d07)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98a0b93dff662d07)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98a0b93dff662d07)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98a0b93dff662d07)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98a0b93dff662d07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98a0b93dff662d07)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98a0b93dff662d07)]
    fn rust_98a0b93dff662d07(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98a0b93dff662d07"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98a0b93dff662d07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98A0B93DFF662D07,
        GROUP_NAME,
        "count_rust_pattern_98a0b93dff662d07"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98a0b93dff662d07)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98a0b93dff662d07)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98a0b93dff662d07)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98a0b93dff662d07)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98a0b93dff662d07)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98a0b93dff662d07)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98a0b93dff662d07)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98a0b93dff662d07)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98a0b93dff662d07)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98a0b93dff662d07)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98a0b93dff662d07)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98a0b93dff662d07)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98a0b93dff662d07)]
    fn reference_98a0b93dff662d07(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98a0b93dff662d07"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d30b97c576761e60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D30B97C576761E60,
        GROUP_NAME,
        "count_java_can_t_merge_a_d30b97c576761e60"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d30b97c576761e60)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d30b97c576761e60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d30b97c576761e60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d30b97c576761e60)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d30b97c576761e60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d30b97c576761e60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d30b97c576761e60)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d30b97c576761e60)]
    #[bench::space_run(args = (8usize), setup = setup_native_d30b97c576761e60)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d30b97c576761e60)]
    #[bench::alternating(args = (10usize), setup = setup_native_d30b97c576761e60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d30b97c576761e60)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d30b97c576761e60)]
    fn native_d30b97c576761e60(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d30b97c576761e60"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d30b97c576761e60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D30B97C576761E60,
        GROUP_NAME,
        "count_rust_can_t_merge_a_d30b97c576761e60"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d30b97c576761e60)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d30b97c576761e60)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d30b97c576761e60)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d30b97c576761e60)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d30b97c576761e60)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d30b97c576761e60)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d30b97c576761e60)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d30b97c576761e60)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d30b97c576761e60)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d30b97c576761e60)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d30b97c576761e60)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d30b97c576761e60)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d30b97c576761e60)]
    fn rust_d30b97c576761e60(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d30b97c576761e60"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d30b97c576761e60(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D30B97C576761E60,
        GROUP_NAME,
        "count_rust_can_t_merge_a_d30b97c576761e60"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d30b97c576761e60)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d30b97c576761e60)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d30b97c576761e60)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d30b97c576761e60)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d30b97c576761e60)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d30b97c576761e60)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d30b97c576761e60)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d30b97c576761e60)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d30b97c576761e60)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d30b97c576761e60)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d30b97c576761e60)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d30b97c576761e60)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d30b97c576761e60)]
    fn reference_d30b97c576761e60(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d30b97c576761e60"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f25120230c28b204(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F25120230C28B204,
        GROUP_NAME,
        "count_rust_hashtable_l_f25120230c28b204"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f25120230c28b204)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f25120230c28b204)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f25120230c28b204)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f25120230c28b204)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f25120230c28b204)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f25120230c28b204)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f25120230c28b204)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f25120230c28b204)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f25120230c28b204)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f25120230c28b204)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f25120230c28b204)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f25120230c28b204)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f25120230c28b204)]
    fn rust_f25120230c28b204(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f25120230c28b204"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f25120230c28b204(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F25120230C28B204,
        GROUP_NAME,
        "count_rust_hashtable_l_f25120230c28b204"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f25120230c28b204)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f25120230c28b204)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f25120230c28b204)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f25120230c28b204)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f25120230c28b204)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f25120230c28b204)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f25120230c28b204)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f25120230c28b204)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f25120230c28b204)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f25120230c28b204)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f25120230c28b204)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f25120230c28b204)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f25120230c28b204)]
    fn reference_f25120230c28b204(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f25120230c28b204"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a68d4df7068e5cbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A68D4DF7068E5CBD,
        GROUP_NAME,
        "count_java_tracker_a68d4df7068e5cbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a68d4df7068e5cbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a68d4df7068e5cbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a68d4df7068e5cbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a68d4df7068e5cbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a68d4df7068e5cbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a68d4df7068e5cbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a68d4df7068e5cbd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a68d4df7068e5cbd)]
    #[bench::space_run(args = (8usize), setup = setup_native_a68d4df7068e5cbd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a68d4df7068e5cbd)]
    #[bench::alternating(args = (10usize), setup = setup_native_a68d4df7068e5cbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a68d4df7068e5cbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a68d4df7068e5cbd)]
    fn native_a68d4df7068e5cbd(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a68d4df7068e5cbd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a68d4df7068e5cbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A68D4DF7068E5CBD,
        GROUP_NAME,
        "count_rust_tracker_a68d4df7068e5cbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a68d4df7068e5cbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a68d4df7068e5cbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a68d4df7068e5cbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a68d4df7068e5cbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a68d4df7068e5cbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a68d4df7068e5cbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a68d4df7068e5cbd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a68d4df7068e5cbd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a68d4df7068e5cbd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a68d4df7068e5cbd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a68d4df7068e5cbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a68d4df7068e5cbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a68d4df7068e5cbd)]
    fn rust_a68d4df7068e5cbd(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a68d4df7068e5cbd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a68d4df7068e5cbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A68D4DF7068E5CBD,
        GROUP_NAME,
        "count_rust_tracker_a68d4df7068e5cbd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a68d4df7068e5cbd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a68d4df7068e5cbd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a68d4df7068e5cbd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a68d4df7068e5cbd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a68d4df7068e5cbd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a68d4df7068e5cbd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a68d4df7068e5cbd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a68d4df7068e5cbd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a68d4df7068e5cbd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a68d4df7068e5cbd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a68d4df7068e5cbd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a68d4df7068e5cbd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a68d4df7068e5cbd)]
    fn reference_a68d4df7068e5cbd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a68d4df7068e5cbd"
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
                criterion::BenchmarkId::new(RUST_23404CDBF8105460.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_23404cdbf8105460(regime);
                    bencher.iter(|| rust_23404cdbf8105460(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_23404CDBF8105460.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_23404cdbf8105460(regime);
                    bencher.iter(|| reference_23404cdbf8105460(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_25EE43311567AD02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_25ee43311567ad02(regime);
                    bencher.iter(|| native_25ee43311567ad02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_25EE43311567AD02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_25ee43311567ad02(regime);
                    bencher.iter(|| rust_25ee43311567ad02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_25EE43311567AD02.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_25ee43311567ad02(regime);
                    bencher.iter(|| reference_25ee43311567ad02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_38C3F25E44C9DE09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_38c3f25e44c9de09(regime);
                    bencher.iter(|| native_38c3f25e44c9de09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38C3F25E44C9DE09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38c3f25e44c9de09(regime);
                    bencher.iter(|| rust_38c3f25e44c9de09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38C3F25E44C9DE09.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38c3f25e44c9de09(regime);
                    bencher.iter(|| reference_38c3f25e44c9de09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_470F5C7043D76177.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_470f5c7043d76177(regime);
                    bencher.iter(|| native_470f5c7043d76177(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_470F5C7043D76177.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_470f5c7043d76177(regime);
                    bencher.iter(|| rust_470f5c7043d76177(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_470F5C7043D76177.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_470f5c7043d76177(regime);
                    bencher.iter(|| reference_470f5c7043d76177(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4AEFCB66AB14B683.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4aefcb66ab14b683(regime);
                    bencher.iter(|| native_4aefcb66ab14b683(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4AEFCB66AB14B683.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4aefcb66ab14b683(regime);
                    bencher.iter(|| rust_4aefcb66ab14b683(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4AEFCB66AB14B683.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4aefcb66ab14b683(regime);
                    bencher.iter(|| reference_4aefcb66ab14b683(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4D2D34C4268CFEAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4d2d34c4268cfeab(regime);
                    bencher.iter(|| native_4d2d34c4268cfeab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4D2D34C4268CFEAB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4d2d34c4268cfeab(regime);
                    bencher.iter(|| rust_4d2d34c4268cfeab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4D2D34C4268CFEAB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4d2d34c4268cfeab(regime);
                    bencher.iter(|| reference_4d2d34c4268cfeab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7104C2D443CEB0DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7104c2d443ceb0df(regime);
                    bencher.iter(|| native_7104c2d443ceb0df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7104C2D443CEB0DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7104c2d443ceb0df(regime);
                    bencher.iter(|| rust_7104c2d443ceb0df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7104C2D443CEB0DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7104c2d443ceb0df(regime);
                    bencher.iter(|| reference_7104c2d443ceb0df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A86BA2E89D2F4C5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a86ba2e89d2f4c5d(regime);
                    bencher.iter(|| native_a86ba2e89d2f4c5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A86BA2E89D2F4C5D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a86ba2e89d2f4c5d(regime);
                    bencher.iter(|| rust_a86ba2e89d2f4c5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A86BA2E89D2F4C5D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a86ba2e89d2f4c5d(regime);
                    bencher.iter(|| reference_a86ba2e89d2f4c5d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD29D4CD1573C586.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad29d4cd1573c586(regime);
                    bencher.iter(|| rust_ad29d4cd1573c586(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD29D4CD1573C586.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad29d4cd1573c586(regime);
                    bencher.iter(|| reference_ad29d4cd1573c586(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C417B162DE88AFAE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c417b162de88afae(regime);
                    bencher.iter(|| rust_c417b162de88afae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C417B162DE88AFAE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c417b162de88afae(regime);
                    bencher.iter(|| reference_c417b162de88afae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CC1FB7EB8B25EAD2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cc1fb7eb8b25ead2(regime);
                    bencher.iter(|| native_cc1fb7eb8b25ead2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC1FB7EB8B25EAD2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc1fb7eb8b25ead2(regime);
                    bencher.iter(|| rust_cc1fb7eb8b25ead2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC1FB7EB8B25EAD2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc1fb7eb8b25ead2(regime);
                    bencher.iter(|| reference_cc1fb7eb8b25ead2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F2EF7536C7530C0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f2ef7536c7530c0c(regime);
                    bencher.iter(|| rust_f2ef7536c7530c0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F2EF7536C7530C0C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f2ef7536c7530c0c(regime);
                    bencher.iter(|| reference_f2ef7536c7530c0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F542FCD030AD2901.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f542fcd030ad2901(regime);
                    bencher.iter(|| native_f542fcd030ad2901(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F542FCD030AD2901.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f542fcd030ad2901(regime);
                    bencher.iter(|| rust_f542fcd030ad2901(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F542FCD030AD2901.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f542fcd030ad2901(regime);
                    bencher.iter(|| reference_f542fcd030ad2901(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8D9A80A349054613.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8d9a80a349054613(regime);
                    bencher.iter(|| native_8d9a80a349054613(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D9A80A349054613.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d9a80a349054613(regime);
                    bencher.iter(|| rust_8d9a80a349054613(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D9A80A349054613.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d9a80a349054613(regime);
                    bencher.iter(|| reference_8d9a80a349054613(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0F0ABB4767ECC5E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0f0abb4767ecc5e3(regime);
                    bencher.iter(|| native_0f0abb4767ecc5e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F0ABB4767ECC5E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f0abb4767ecc5e3(regime);
                    bencher.iter(|| rust_0f0abb4767ecc5e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F0ABB4767ECC5E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f0abb4767ecc5e3(regime);
                    bencher.iter(|| reference_0f0abb4767ecc5e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5FBBD6F088CDFFC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5fbbd6f088cdffc1(regime);
                    bencher.iter(|| native_5fbbd6f088cdffc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5FBBD6F088CDFFC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5fbbd6f088cdffc1(regime);
                    bencher.iter(|| rust_5fbbd6f088cdffc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5FBBD6F088CDFFC1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5fbbd6f088cdffc1(regime);
                    bencher.iter(|| reference_5fbbd6f088cdffc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_63EF4014B02C29AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_63ef4014b02c29af(regime);
                    bencher.iter(|| native_63ef4014b02c29af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63EF4014B02C29AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63ef4014b02c29af(regime);
                    bencher.iter(|| rust_63ef4014b02c29af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63EF4014B02C29AF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63ef4014b02c29af(regime);
                    bencher.iter(|| reference_63ef4014b02c29af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_85FB62AE98065991.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_85fb62ae98065991(regime);
                    bencher.iter(|| native_85fb62ae98065991(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85FB62AE98065991.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85fb62ae98065991(regime);
                    bencher.iter(|| rust_85fb62ae98065991(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85FB62AE98065991.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85fb62ae98065991(regime);
                    bencher.iter(|| reference_85fb62ae98065991(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FDE21E8EF4B85A93.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fde21e8ef4b85a93(regime);
                    bencher.iter(|| native_fde21e8ef4b85a93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FDE21E8EF4B85A93.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fde21e8ef4b85a93(regime);
                    bencher.iter(|| rust_fde21e8ef4b85a93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FDE21E8EF4B85A93.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fde21e8ef4b85a93(regime);
                    bencher.iter(|| reference_fde21e8ef4b85a93(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B04C481B955A7060.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b04c481b955a7060(regime);
                    bencher.iter(|| native_b04c481b955a7060(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B04C481B955A7060.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b04c481b955a7060(regime);
                    bencher.iter(|| rust_b04c481b955a7060(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B04C481B955A7060.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b04c481b955a7060(regime);
                    bencher.iter(|| reference_b04c481b955a7060(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D94468F24410E22B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d94468f24410e22b(regime);
                    bencher.iter(|| native_d94468f24410e22b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D94468F24410E22B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d94468f24410e22b(regime);
                    bencher.iter(|| rust_d94468f24410e22b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D94468F24410E22B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d94468f24410e22b(regime);
                    bencher.iter(|| reference_d94468f24410e22b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FE125D6C551059BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fe125d6c551059bb(regime);
                    bencher.iter(|| native_fe125d6c551059bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE125D6C551059BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe125d6c551059bb(regime);
                    bencher.iter(|| rust_fe125d6c551059bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE125D6C551059BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe125d6c551059bb(regime);
                    bencher.iter(|| reference_fe125d6c551059bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E8A722C3FD960B4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e8a722c3fd960b4d(regime);
                    bencher.iter(|| native_e8a722c3fd960b4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E8A722C3FD960B4D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e8a722c3fd960b4d(regime);
                    bencher.iter(|| rust_e8a722c3fd960b4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E8A722C3FD960B4D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e8a722c3fd960b4d(regime);
                    bencher.iter(|| reference_e8a722c3fd960b4d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1CAA7D3DB47D21EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1caa7d3db47d21ee(regime);
                    bencher.iter(|| rust_1caa7d3db47d21ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1CAA7D3DB47D21EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1caa7d3db47d21ee(regime);
                    bencher.iter(|| reference_1caa7d3db47d21ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4E4F6A8246D19AFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4e4f6a8246d19aff(regime);
                    bencher.iter(|| native_4e4f6a8246d19aff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E4F6A8246D19AFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e4f6a8246d19aff(regime);
                    bencher.iter(|| rust_4e4f6a8246d19aff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E4F6A8246D19AFF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e4f6a8246d19aff(regime);
                    bencher.iter(|| reference_4e4f6a8246d19aff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5292AE21C9D131FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5292ae21c9d131fa(regime);
                    bencher.iter(|| native_5292ae21c9d131fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5292AE21C9D131FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5292ae21c9d131fa(regime);
                    bencher.iter(|| rust_5292ae21c9d131fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5292AE21C9D131FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5292ae21c9d131fa(regime);
                    bencher.iter(|| reference_5292ae21c9d131fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_81666275867FC808.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_81666275867fc808(regime);
                    bencher.iter(|| native_81666275867fc808(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_81666275867FC808.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_81666275867fc808(regime);
                    bencher.iter(|| rust_81666275867fc808(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_81666275867FC808.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_81666275867fc808(regime);
                    bencher.iter(|| reference_81666275867fc808(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_87F04FAF8FAAC9CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_87f04faf8faac9cb(regime);
                    bencher.iter(|| native_87f04faf8faac9cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_87F04FAF8FAAC9CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_87f04faf8faac9cb(regime);
                    bencher.iter(|| rust_87f04faf8faac9cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_87F04FAF8FAAC9CB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_87f04faf8faac9cb(regime);
                    bencher.iter(|| reference_87f04faf8faac9cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98A0B93DFF662D07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98a0b93dff662d07(regime);
                    bencher.iter(|| rust_98a0b93dff662d07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98A0B93DFF662D07.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98a0b93dff662d07(regime);
                    bencher.iter(|| reference_98a0b93dff662d07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D30B97C576761E60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d30b97c576761e60(regime);
                    bencher.iter(|| native_d30b97c576761e60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D30B97C576761E60.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d30b97c576761e60(regime);
                    bencher.iter(|| rust_d30b97c576761e60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D30B97C576761E60.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d30b97c576761e60(regime);
                    bencher.iter(|| reference_d30b97c576761e60(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F25120230C28B204.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f25120230c28b204(regime);
                    bencher.iter(|| rust_f25120230c28b204(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F25120230C28B204.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f25120230c28b204(regime);
                    bencher.iter(|| reference_f25120230c28b204(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A68D4DF7068E5CBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a68d4df7068e5cbd(regime);
                    bencher.iter(|| native_a68d4df7068e5cbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A68D4DF7068E5CBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a68d4df7068e5cbd(regime);
                    bencher.iter(|| rust_a68d4df7068e5cbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A68D4DF7068E5CBD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a68d4df7068e5cbd(regime);
                    bencher.iter(|| reference_a68d4df7068e5cbd(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_23404CDBF8105460 , REFERENCE_23404CDBF8105460 , NATIVE_25EE43311567AD02 , RUST_25EE43311567AD02 , REFERENCE_25EE43311567AD02 , NATIVE_38C3F25E44C9DE09 , RUST_38C3F25E44C9DE09 , REFERENCE_38C3F25E44C9DE09 , NATIVE_470F5C7043D76177 , RUST_470F5C7043D76177 , REFERENCE_470F5C7043D76177 , NATIVE_4AEFCB66AB14B683 , RUST_4AEFCB66AB14B683 , REFERENCE_4AEFCB66AB14B683 , NATIVE_4D2D34C4268CFEAB , RUST_4D2D34C4268CFEAB , REFERENCE_4D2D34C4268CFEAB , NATIVE_7104C2D443CEB0DF , RUST_7104C2D443CEB0DF , REFERENCE_7104C2D443CEB0DF , NATIVE_A86BA2E89D2F4C5D , RUST_A86BA2E89D2F4C5D , REFERENCE_A86BA2E89D2F4C5D , RUST_AD29D4CD1573C586 , REFERENCE_AD29D4CD1573C586 , RUST_C417B162DE88AFAE , REFERENCE_C417B162DE88AFAE , NATIVE_CC1FB7EB8B25EAD2 , RUST_CC1FB7EB8B25EAD2 , REFERENCE_CC1FB7EB8B25EAD2 , RUST_F2EF7536C7530C0C , REFERENCE_F2EF7536C7530C0C , NATIVE_F542FCD030AD2901 , RUST_F542FCD030AD2901 , REFERENCE_F542FCD030AD2901 , NATIVE_8D9A80A349054613 , RUST_8D9A80A349054613 , REFERENCE_8D9A80A349054613 , NATIVE_0F0ABB4767ECC5E3 , RUST_0F0ABB4767ECC5E3 , REFERENCE_0F0ABB4767ECC5E3 , NATIVE_5FBBD6F088CDFFC1 , RUST_5FBBD6F088CDFFC1 , REFERENCE_5FBBD6F088CDFFC1 , NATIVE_63EF4014B02C29AF , RUST_63EF4014B02C29AF , REFERENCE_63EF4014B02C29AF , NATIVE_85FB62AE98065991 , RUST_85FB62AE98065991 , REFERENCE_85FB62AE98065991 , NATIVE_FDE21E8EF4B85A93 , RUST_FDE21E8EF4B85A93 , REFERENCE_FDE21E8EF4B85A93 , NATIVE_B04C481B955A7060 , RUST_B04C481B955A7060 , REFERENCE_B04C481B955A7060 , NATIVE_D94468F24410E22B , RUST_D94468F24410E22B , REFERENCE_D94468F24410E22B , NATIVE_FE125D6C551059BB , RUST_FE125D6C551059BB , REFERENCE_FE125D6C551059BB , NATIVE_E8A722C3FD960B4D , RUST_E8A722C3FD960B4D , REFERENCE_E8A722C3FD960B4D , RUST_1CAA7D3DB47D21EE , REFERENCE_1CAA7D3DB47D21EE , NATIVE_4E4F6A8246D19AFF , RUST_4E4F6A8246D19AFF , REFERENCE_4E4F6A8246D19AFF , NATIVE_5292AE21C9D131FA , RUST_5292AE21C9D131FA , REFERENCE_5292AE21C9D131FA , NATIVE_81666275867FC808 , RUST_81666275867FC808 , REFERENCE_81666275867FC808 , NATIVE_87F04FAF8FAAC9CB , RUST_87F04FAF8FAAC9CB , REFERENCE_87F04FAF8FAAC9CB , RUST_98A0B93DFF662D07 , REFERENCE_98A0B93DFF662D07 , NATIVE_D30B97C576761E60 , RUST_D30B97C576761E60 , REFERENCE_D30B97C576761E60 , RUST_F25120230C28B204 , REFERENCE_F25120230C28B204 , NATIVE_A68D4DF7068E5CBD , RUST_A68D4DF7068E5CBD , REFERENCE_A68D4DF7068E5CBD] , } , } ,);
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
