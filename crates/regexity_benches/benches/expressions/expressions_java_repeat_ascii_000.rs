//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_repeat_ascii_000";
regexity::regex!(Native0, "((%[a-fA-F0-9][a-fA-F0-9])+)", dialect = Java);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "((%[a-fA-F0-9][a-fA-F0-9])+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "([0-9a-zA-Z\\-%._:]*)", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "([0-9a-zA-Z\\-%._:]*)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "([1-9][0-9]+)-?bit", dialect = Java);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "([1-9][0-9]+)-?bit", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "([0-9\\.]+-[a-z0-9]+)-SNAPSHOT", dialect = Java);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "([0-9\\.]+-[a-z0-9]+)-SNAPSHOT", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "([0-9a-f]{8})([0-9a-f]{4})([0-9a-f]{4})([0-9a-f]{4})([0-9a-f]+)",
    dialect = Java
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "([0-9a-f]{8})([0-9a-f]{4})([0-9a-f]{4})([0-9a-f]{4})([0-9a-f]+)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "([0-9a-z]{4})_([0-9a-z]{4})_([0-9a-z]{5})([0-9a-z]{13})",
    dialect = Java
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "([0-9a-z]{4})_([0-9a-z]{4})_([0-9a-z]{5})([0-9a-z]{13})",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "([0-9a-zA-Z\\-%._:]*):([0-9]+)", dialect = Java);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "([0-9a-zA-Z\\-%._:]*):([0-9]+)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "[A-Za-z]([A-Za-z0-9]*)", dialect = Java);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "[A-Za-z]([A-Za-z0-9]*)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "[a-zA-Z_$][a-zA-Z0-9_$]*", dialect = Java);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "[a-zA-Z_$][a-zA-Z0-9_$]*", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "[a-zA-Z_][a-zA-Z0-9_-]*", dialect = Java);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "[a-zA-Z_][a-zA-Z0-9_-]*", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "[a-z][a-z0-9_]*", dialect = Java);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "[a-z][a-z0-9_]*", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[a-z0-9+/=][a-z0-9+/=\\r\\n]*", dialect = Java);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[a-z0-9+/=][a-z0-9+/=\\r\\n]*", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "[1-9][0-9]*", dialect = Java);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "[1-9][0-9]*", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "[0-9a-f]+[\\.]{2,3}[0-9a-f]+", dialect = Java);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "[0-9a-f]+[\\.]{2,3}[0-9a-f]+", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "[0-9]+%?", dialect = Java);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "[0-9]+%?", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "[0-9a-f]{28}\\.xml", dialect = Java);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "[0-9a-f]{28}\\.xml", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "[A-Fa-f0-9]{8}\\-[A-Fa-f0-9]{4}\\-[A-Fa-f0-9]{4}\\-[A-Fa-f0-9]{4}\\-[A-Fa-f0-9]{12}",
    dialect = Java
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "[A-Fa-f0-9]{8}\\-[A-Fa-f0-9]{4}\\-[A-Fa-f0-9]{4}\\-[A-Fa-f0-9]{4}\\-[A-Fa-f0-9]{12}",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "[0-9A-Fa-f]{8}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{12}",
    dialect = Java
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "[0-9A-Fa-f]{8}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{12}",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "[ \t]*<", dialect = Java);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "[ \t]*<", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "[ \t]*;", dialect = Java);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "[ \t]*;", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\{?[A-Za-z0-9+/]+={0,2}}?", dialect = Java);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\{?[A-Za-z0-9+/]+={0,2}}?", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\[?\\]?", dialect = Java);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\[?\\]?", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "/users/([a-z][a-z0-9-.]*)", dialect = Java);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "/users/([a-z][a-z0-9-.]*)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\$([A-Za-z_]{1}[A-Za-z0-9_]*)", dialect = Java);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\$([A-Za-z_]{1}[A-Za-z0-9_]*)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "-Xmx([0-9]+[kKmMgGtT])", dialect = Java);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "-Xmx([0-9]+[kKmMgGtT])", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "tzdata(?<ver>[0-9]{4}[A-z])", dialect = Java);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "tzdata(?<ver>[0-9]{4}[A-z])", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "_(job_[0-9]+_[0-9]+)_", dialect = Java);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "_(job_[0-9]+_[0-9]+)_", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\\\(x[0-9a-fA-F]{2})", dialect = Java);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\\\(x[0-9a-fA-F]{2})", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "-Xmx([0-9]+)([mMgG])", dialect = Java);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "-Xmx([0-9]+)([mMgG])", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "# lint: ([a-z\\-]+)", dialect = Java);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "# lint: ([a-z\\-]+)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "=\\?([0-9a-zA-Z-_]+)\\?B\\?([+/0-9a-zA-Z]+=*)\\?=",
    dialect = Java
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "=\\?([0-9a-zA-Z-_]+)\\?B\\?([+/0-9a-zA-Z]+=*)\\?=",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\\{([0-9A-Fa-f]+),([0-9A-Fa-f]+)}",
    dialect = Java
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\{([0-9A-Fa-f]+),([0-9A-Fa-f]+)}", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 534usize,
        id: "7f1a31a33fd86343",
        pattern: "((%[a-fA-F0-9][a-fA-F0-9])+)",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/common/src/main/java/org/keycloak/common/util/Encode.java",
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
        index: 2346usize,
        id: "32e7d2720f3a1b0b",
        pattern: "([0-9a-zA-Z\\-%._:]*)",
        engine: "Java Pattern",
        url: "https://github.com/apache/kafka/blob/74e37d733b9515823c5100ce30ad1211f25a6b3f/clients/src/main/java/org/apache/kafka/common/utils/Utils.java",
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
        index: 2349usize,
        id: "f51404d6250d15a7",
        pattern: "([1-9][0-9]+)-?bit",
        engine: "Java Pattern",
        url: "https://github.com/netty/netty/blob/b75f5fd44a6f5877dfcf5b74e74dfead995851ad/common/src/main/java/io/netty/util/internal/PlatformDependent.java",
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
        index: 2323usize,
        id: "e7e29efe068388c0",
        pattern: "([0-9\\.]+-[a-z0-9]+)-SNAPSHOT",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/build-tools-internal/src/main/java/org/elasticsearch/gradle/internal/RepositoriesSetupPlugin.java",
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
        index: 2344usize,
        id: "b54353fe02eec3b1",
        pattern: "([0-9a-f]{8})([0-9a-f]{4})([0-9a-f]{4})([0-9a-f]{4})([0-9a-f]+)",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/service/snapshot/SnapshotLoader.java",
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
        index: 2348usize,
        id: "6d019e968c33ec26",
        pattern: "([0-9a-z]{4})_([0-9a-z]{4})_([0-9a-z]{5})([0-9a-z]{13})",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/io/sstable/UUIDBasedSSTableId.java",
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
        index: 2347usize,
        id: "a7915baec85071eb",
        pattern: "([0-9a-zA-Z\\-%._:]*):([0-9]+)",
        engine: "Java Pattern",
        url: "https://github.com/apache/kafka/blob/74e37d733b9515823c5100ce30ad1211f25a6b3f/clients/src/main/java/org/apache/kafka/common/network/ServerConnectionId.java",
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
        index: 5587usize,
        id: "3f75ffaf5d0fe7d0",
        pattern: "[A-Za-z]([A-Za-z0-9]*)",
        engine: "Java Pattern",
        url: "https://github.com/apache/kafka/blob/74e37d733b9515823c5100ce30ad1211f25a6b3f/generator/src/main/java/org/apache/kafka/message/FieldSpec.java",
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
        index: 6184usize,
        id: "22c919a7f0d06575",
        pattern: "[a-zA-Z_$][a-zA-Z0-9_$]*",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/imports/UnusedImportsCheck.java",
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
        index: 6188usize,
        id: "a0e65bd4322f8054",
        pattern: "[a-zA-Z_][a-zA-Z0-9_-]*",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/logstash/src/main/java/org/elasticsearch/xpack/logstash/rest/RestPutPipelineAction.java",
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
        index: 6201usize,
        id: "c7a3e91cb97f33de",
        pattern: "[a-z][a-z0-9_]*",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/cql3/ColumnIdentifier.java",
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
        index: 6131usize,
        id: "cb9325c529b7798b",
        pattern: "[a-z0-9+/=][a-z0-9+/=\\r\\n]*",
        engine: "Java Pattern",
        url: "https://github.com/netty/netty/blob/b75f5fd44a6f5877dfcf5b74e74dfead995851ad/handler/src/main/java/io/netty/handler/ssl/PemReader.java",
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
        index: 5520usize,
        id: "e09515a9efdf4ef8",
        pattern: "[1-9][0-9]*",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-yarn-project/hadoop-yarn/hadoop-yarn-common/src/main/java/org/apache/hadoop/yarn/util/ProcfsBasedProcessTree.java",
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
        index: 5508usize,
        id: "bd1658d43d1ae518",
        pattern: "[0-9a-f]+[\\.]{2,3}[0-9a-f]+",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/git4idea/backend/src/push/GitPushNativeResultParser.java",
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
        index: 5491usize,
        id: "d648b3d44667f274",
        pattern: "[0-9]+%?",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/theme/KeycloakSanitizerPolicy.java",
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
        index: 5509usize,
        id: "bd4f0d3c6335d61c",
        pattern: "[0-9a-f]{28}\\.xml",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/jenkins/fingerprints/FileFingerprintStorage.java",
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
        index: 5572usize,
        id: "0c715161a1149b12",
        pattern: "[A-Fa-f0-9]{8}\\-[A-Fa-f0-9]{4}\\-[A-Fa-f0-9]{4}\\-[A-Fa-f0-9]{4}\\-[A-Fa-f0-9]{12}",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/db/marshal/UUIDType.java",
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
        index: 5485usize,
        id: "e40a3e74244eaf16",
        pattern: "[0-9A-Fa-f]{8}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{12}",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/model/jpa/src/main/java/org/keycloak/storage/jpa/KeyUtils.java",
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
        index: 5284usize,
        id: "37e3b4c353eaeeee",
        pattern: "[ \t]*<",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-tools/hadoop-rumen/src/main/java/org/apache/hadoop/tools/rumen/HadoopLogsAnalyzer.java",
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
        index: 5283usize,
        id: "37e3b7c353eaf407",
        pattern: "[ \t]*;",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/server/src/main/java/org/elasticsearch/rest/RestRequest.java",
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
        index: 8478usize,
        id: "83fab3d9bc48e597",
        pattern: "\\{?[A-Za-z0-9+/]+={0,2}}?",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/util/Secret.java",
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
        index: 7378usize,
        id: "64fe81e069dbd19f",
        pattern: "\\[?\\]?",
        engine: "Java Pattern",
        url: "https://github.com/apache/kafka/blob/74e37d733b9515823c5100ce30ad1211f25a6b3f/tools/src/main/java/org/apache/kafka/tools/ConfigCommand.java",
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
        index: 3671usize,
        id: "29360417f36f0887",
        pattern: "/users/([a-z][a-z0-9-.]*)",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-registry/src/main/java/org/apache/hadoop/registry/client/binding/RegistryPathUtils.java",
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
        index: 6255usize,
        id: "88daf22cad24469f",
        pattern: "\\$([A-Za-z_]{1}[A-Za-z0-9_]*)",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/util/StringUtils.java",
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
        index: 3367usize,
        id: "09f428a23d979f8b",
        pattern: "-Xmx([0-9]+[kKmMgGtT])",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-tools/hadoop-rumen/src/main/java/org/apache/hadoop/tools/rumen/JobBuilder.java",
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
        index: 13832usize,
        id: "43562b31bead7178",
        pattern: "tzdata(?<ver>[0-9]{4}[A-z])",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/jdk/src/classes/build/tools/tzdb/TzdbZoneRulesCompiler.java",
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
        index: 12982usize,
        id: "ca80017a63359af5",
        pattern: "_(job_[0-9]+_[0-9]+)_",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-tools/hadoop-rumen/src/main/java/org/apache/hadoop/tools/rumen/ParsedConfigFile.java",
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
        index: 7497usize,
        id: "f7e57a6dde84c3e4",
        pattern: "\\\\(x[0-9a-fA-F]{2})",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/json/src/com/intellij/json/json5/codeinsight/Json5JsonLiteralChecker.java",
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
        index: 3366usize,
        id: "8a5a24ab99031042",
        pattern: "-Xmx([0-9]+)([mMgG])",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-tools/hadoop-rumen/src/main/java/org/apache/hadoop/tools/rumen/ParsedConfigFile.java",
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
        index: 300usize,
        id: "6bf0233f68b053b2",
        pattern: "# lint: ([a-z\\-]+)",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/langtools/tools/propertiesparser/parser/MessageLine.java",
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
        index: 4499usize,
        id: "56234f2b6a48ee34",
        pattern: "=\\?([0-9a-zA-Z-_]+)\\?B\\?([+/0-9a-zA-Z]+=*)\\?=",
        engine: "Java Pattern",
        url: "https://github.com/spring-projects/spring-framework/blob/b28569119fe7193adb4035d156b00b701c810a89/spring-web/src/main/java/org/springframework/http/ContentDisposition.java",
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
        index: 8459usize,
        id: "637ba19c4bfe9aeb",
        pattern: "\\{([0-9A-Fa-f]+),([0-9A-Fa-f]+)}",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.base/share/classes/sun/security/ssl/PredefinedDHParameterSpecs.java",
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
    fn setup_rust_7f1a31a33fd86343(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7F1A31A33FD86343,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_7f1a31a33fd86343"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7f1a31a33fd86343)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f1a31a33fd86343)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f1a31a33fd86343)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f1a31a33fd86343)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f1a31a33fd86343)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f1a31a33fd86343)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f1a31a33fd86343)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f1a31a33fd86343)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f1a31a33fd86343)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f1a31a33fd86343)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f1a31a33fd86343)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f1a31a33fd86343)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f1a31a33fd86343)]
    fn rust_7f1a31a33fd86343(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f1a31a33fd86343"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f1a31a33fd86343(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F1A31A33FD86343,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_7f1a31a33fd86343"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f1a31a33fd86343)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f1a31a33fd86343)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f1a31a33fd86343)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f1a31a33fd86343)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f1a31a33fd86343)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f1a31a33fd86343)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f1a31a33fd86343)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f1a31a33fd86343)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f1a31a33fd86343)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f1a31a33fd86343)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f1a31a33fd86343)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f1a31a33fd86343)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f1a31a33fd86343)]
    fn reference_7f1a31a33fd86343(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f1a31a33fd86343"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_32e7d2720f3a1b0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_32E7D2720F3A1B0B,
        GROUP_NAME,
        "count_rust_0_9a_za_z_32e7d2720f3a1b0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_32e7d2720f3a1b0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_32e7d2720f3a1b0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_32e7d2720f3a1b0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_32e7d2720f3a1b0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_32e7d2720f3a1b0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_32e7d2720f3a1b0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_32e7d2720f3a1b0b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_32e7d2720f3a1b0b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_32e7d2720f3a1b0b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_32e7d2720f3a1b0b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_32e7d2720f3a1b0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_32e7d2720f3a1b0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_32e7d2720f3a1b0b)]
    fn rust_32e7d2720f3a1b0b(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_32e7d2720f3a1b0b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_32e7d2720f3a1b0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_32E7D2720F3A1B0B,
        GROUP_NAME,
        "count_rust_0_9a_za_z_32e7d2720f3a1b0b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_32e7d2720f3a1b0b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_32e7d2720f3a1b0b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_32e7d2720f3a1b0b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_32e7d2720f3a1b0b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_32e7d2720f3a1b0b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_32e7d2720f3a1b0b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_32e7d2720f3a1b0b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_32e7d2720f3a1b0b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_32e7d2720f3a1b0b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_32e7d2720f3a1b0b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_32e7d2720f3a1b0b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_32e7d2720f3a1b0b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_32e7d2720f3a1b0b)]
    fn reference_32e7d2720f3a1b0b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_32e7d2720f3a1b0b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f51404d6250d15a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F51404D6250D15A7,
        GROUP_NAME,
        "count_rust_1_9_0_9_f51404d6250d15a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f51404d6250d15a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f51404d6250d15a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f51404d6250d15a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f51404d6250d15a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f51404d6250d15a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f51404d6250d15a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f51404d6250d15a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f51404d6250d15a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f51404d6250d15a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f51404d6250d15a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f51404d6250d15a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f51404d6250d15a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f51404d6250d15a7)]
    fn rust_f51404d6250d15a7(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f51404d6250d15a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f51404d6250d15a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F51404D6250D15A7,
        GROUP_NAME,
        "count_rust_1_9_0_9_f51404d6250d15a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f51404d6250d15a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f51404d6250d15a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f51404d6250d15a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f51404d6250d15a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f51404d6250d15a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f51404d6250d15a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f51404d6250d15a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f51404d6250d15a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f51404d6250d15a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f51404d6250d15a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f51404d6250d15a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f51404d6250d15a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f51404d6250d15a7)]
    fn reference_f51404d6250d15a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f51404d6250d15a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e7e29efe068388c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E7E29EFE068388C0,
        GROUP_NAME,
        "count_rust_0_9_a_z0_e7e29efe068388c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e7e29efe068388c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e7e29efe068388c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e7e29efe068388c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e7e29efe068388c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e7e29efe068388c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e7e29efe068388c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e7e29efe068388c0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e7e29efe068388c0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e7e29efe068388c0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e7e29efe068388c0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e7e29efe068388c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e7e29efe068388c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e7e29efe068388c0)]
    fn rust_e7e29efe068388c0(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e7e29efe068388c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e7e29efe068388c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E7E29EFE068388C0,
        GROUP_NAME,
        "count_rust_0_9_a_z0_e7e29efe068388c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e7e29efe068388c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e7e29efe068388c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e7e29efe068388c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e7e29efe068388c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e7e29efe068388c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e7e29efe068388c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e7e29efe068388c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e7e29efe068388c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e7e29efe068388c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e7e29efe068388c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e7e29efe068388c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e7e29efe068388c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e7e29efe068388c0)]
    fn reference_e7e29efe068388c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e7e29efe068388c0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b54353fe02eec3b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B54353FE02EEC3B1,
        GROUP_NAME,
        "count_rust_0_9a_f_8_b54353fe02eec3b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b54353fe02eec3b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b54353fe02eec3b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b54353fe02eec3b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b54353fe02eec3b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b54353fe02eec3b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b54353fe02eec3b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b54353fe02eec3b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b54353fe02eec3b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b54353fe02eec3b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b54353fe02eec3b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b54353fe02eec3b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b54353fe02eec3b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b54353fe02eec3b1)]
    fn rust_b54353fe02eec3b1(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b54353fe02eec3b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b54353fe02eec3b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B54353FE02EEC3B1,
        GROUP_NAME,
        "count_rust_0_9a_f_8_b54353fe02eec3b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b54353fe02eec3b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b54353fe02eec3b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b54353fe02eec3b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b54353fe02eec3b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b54353fe02eec3b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b54353fe02eec3b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b54353fe02eec3b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b54353fe02eec3b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b54353fe02eec3b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b54353fe02eec3b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b54353fe02eec3b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b54353fe02eec3b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b54353fe02eec3b1)]
    fn reference_b54353fe02eec3b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b54353fe02eec3b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6d019e968c33ec26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6D019E968C33EC26,
        GROUP_NAME,
        "count_rust_0_9a_z_4_6d019e968c33ec26"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6d019e968c33ec26)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6d019e968c33ec26)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6d019e968c33ec26)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6d019e968c33ec26)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6d019e968c33ec26)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6d019e968c33ec26)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6d019e968c33ec26)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6d019e968c33ec26)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6d019e968c33ec26)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6d019e968c33ec26)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6d019e968c33ec26)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6d019e968c33ec26)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6d019e968c33ec26)]
    fn rust_6d019e968c33ec26(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6d019e968c33ec26"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6d019e968c33ec26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6D019E968C33EC26,
        GROUP_NAME,
        "count_rust_0_9a_z_4_6d019e968c33ec26"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6d019e968c33ec26)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6d019e968c33ec26)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6d019e968c33ec26)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6d019e968c33ec26)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6d019e968c33ec26)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6d019e968c33ec26)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6d019e968c33ec26)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6d019e968c33ec26)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6d019e968c33ec26)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6d019e968c33ec26)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6d019e968c33ec26)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6d019e968c33ec26)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6d019e968c33ec26)]
    fn reference_6d019e968c33ec26(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6d019e968c33ec26"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7915baec85071eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7915BAEC85071EB,
        GROUP_NAME,
        "count_rust_0_9a_za_z_a7915baec85071eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7915baec85071eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7915baec85071eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7915baec85071eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7915baec85071eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7915baec85071eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7915baec85071eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7915baec85071eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7915baec85071eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7915baec85071eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7915baec85071eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7915baec85071eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7915baec85071eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7915baec85071eb)]
    fn rust_a7915baec85071eb(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7915baec85071eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7915baec85071eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7915BAEC85071EB,
        GROUP_NAME,
        "count_rust_0_9a_za_z_a7915baec85071eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7915baec85071eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7915baec85071eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7915baec85071eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7915baec85071eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7915baec85071eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7915baec85071eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7915baec85071eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7915baec85071eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7915baec85071eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7915baec85071eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7915baec85071eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7915baec85071eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7915baec85071eb)]
    fn reference_a7915baec85071eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7915baec85071eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3f75ffaf5d0fe7d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3F75FFAF5D0FE7D0,
        GROUP_NAME,
        "count_rust_a_za_z_a_3f75ffaf5d0fe7d0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3f75ffaf5d0fe7d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3f75ffaf5d0fe7d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3f75ffaf5d0fe7d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3f75ffaf5d0fe7d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3f75ffaf5d0fe7d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3f75ffaf5d0fe7d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3f75ffaf5d0fe7d0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3f75ffaf5d0fe7d0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3f75ffaf5d0fe7d0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3f75ffaf5d0fe7d0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3f75ffaf5d0fe7d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3f75ffaf5d0fe7d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3f75ffaf5d0fe7d0)]
    fn rust_3f75ffaf5d0fe7d0(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3f75ffaf5d0fe7d0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3f75ffaf5d0fe7d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3F75FFAF5D0FE7D0,
        GROUP_NAME,
        "count_rust_a_za_z_a_3f75ffaf5d0fe7d0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3f75ffaf5d0fe7d0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3f75ffaf5d0fe7d0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3f75ffaf5d0fe7d0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3f75ffaf5d0fe7d0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3f75ffaf5d0fe7d0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3f75ffaf5d0fe7d0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3f75ffaf5d0fe7d0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3f75ffaf5d0fe7d0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3f75ffaf5d0fe7d0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3f75ffaf5d0fe7d0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3f75ffaf5d0fe7d0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3f75ffaf5d0fe7d0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3f75ffaf5d0fe7d0)]
    fn reference_3f75ffaf5d0fe7d0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3f75ffaf5d0fe7d0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_22c919a7f0d06575(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_22C919A7F0D06575,
        GROUP_NAME,
        "count_rust_a_za_z_a_22c919a7f0d06575"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_22c919a7f0d06575)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_22c919a7f0d06575)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_22c919a7f0d06575)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_22c919a7f0d06575)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_22c919a7f0d06575)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_22c919a7f0d06575)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_22c919a7f0d06575)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_22c919a7f0d06575)]
    #[bench::space_run(args = (8usize), setup = setup_rust_22c919a7f0d06575)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_22c919a7f0d06575)]
    #[bench::alternating(args = (10usize), setup = setup_rust_22c919a7f0d06575)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_22c919a7f0d06575)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_22c919a7f0d06575)]
    fn rust_22c919a7f0d06575(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_22c919a7f0d06575"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_22c919a7f0d06575(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_22C919A7F0D06575,
        GROUP_NAME,
        "count_rust_a_za_z_a_22c919a7f0d06575"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_22c919a7f0d06575)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_22c919a7f0d06575)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_22c919a7f0d06575)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_22c919a7f0d06575)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_22c919a7f0d06575)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_22c919a7f0d06575)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_22c919a7f0d06575)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_22c919a7f0d06575)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_22c919a7f0d06575)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_22c919a7f0d06575)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_22c919a7f0d06575)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_22c919a7f0d06575)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_22c919a7f0d06575)]
    fn reference_22c919a7f0d06575(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_22c919a7f0d06575"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0e65bd4322f8054(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0E65BD4322F8054,
        GROUP_NAME,
        "count_rust_a_za_z_a_a0e65bd4322f8054"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0e65bd4322f8054)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0e65bd4322f8054)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0e65bd4322f8054)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0e65bd4322f8054)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0e65bd4322f8054)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0e65bd4322f8054)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0e65bd4322f8054)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0e65bd4322f8054)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0e65bd4322f8054)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0e65bd4322f8054)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0e65bd4322f8054)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0e65bd4322f8054)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0e65bd4322f8054)]
    fn rust_a0e65bd4322f8054(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0e65bd4322f8054"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0e65bd4322f8054(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0E65BD4322F8054,
        GROUP_NAME,
        "count_rust_a_za_z_a_a0e65bd4322f8054"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0e65bd4322f8054)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0e65bd4322f8054)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0e65bd4322f8054)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0e65bd4322f8054)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0e65bd4322f8054)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0e65bd4322f8054)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0e65bd4322f8054)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0e65bd4322f8054)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0e65bd4322f8054)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0e65bd4322f8054)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0e65bd4322f8054)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0e65bd4322f8054)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0e65bd4322f8054)]
    fn reference_a0e65bd4322f8054(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0e65bd4322f8054"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c7a3e91cb97f33de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C7A3E91CB97F33DE,
        GROUP_NAME,
        "count_rust_a_z_a_z0_c7a3e91cb97f33de"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c7a3e91cb97f33de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c7a3e91cb97f33de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c7a3e91cb97f33de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c7a3e91cb97f33de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c7a3e91cb97f33de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c7a3e91cb97f33de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c7a3e91cb97f33de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c7a3e91cb97f33de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c7a3e91cb97f33de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c7a3e91cb97f33de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c7a3e91cb97f33de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c7a3e91cb97f33de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c7a3e91cb97f33de)]
    fn rust_c7a3e91cb97f33de(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c7a3e91cb97f33de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c7a3e91cb97f33de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C7A3E91CB97F33DE,
        GROUP_NAME,
        "count_rust_a_z_a_z0_c7a3e91cb97f33de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c7a3e91cb97f33de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c7a3e91cb97f33de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c7a3e91cb97f33de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c7a3e91cb97f33de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c7a3e91cb97f33de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c7a3e91cb97f33de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c7a3e91cb97f33de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c7a3e91cb97f33de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c7a3e91cb97f33de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c7a3e91cb97f33de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c7a3e91cb97f33de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c7a3e91cb97f33de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c7a3e91cb97f33de)]
    fn reference_c7a3e91cb97f33de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c7a3e91cb97f33de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cb9325c529b7798b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CB9325C529B7798B,
        GROUP_NAME,
        "count_rust_a_z0_9_a_cb9325c529b7798b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cb9325c529b7798b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb9325c529b7798b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb9325c529b7798b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb9325c529b7798b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb9325c529b7798b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb9325c529b7798b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb9325c529b7798b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb9325c529b7798b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb9325c529b7798b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb9325c529b7798b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb9325c529b7798b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb9325c529b7798b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb9325c529b7798b)]
    fn rust_cb9325c529b7798b(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb9325c529b7798b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb9325c529b7798b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB9325C529B7798B,
        GROUP_NAME,
        "count_rust_a_z0_9_a_cb9325c529b7798b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb9325c529b7798b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb9325c529b7798b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb9325c529b7798b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb9325c529b7798b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb9325c529b7798b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb9325c529b7798b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb9325c529b7798b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb9325c529b7798b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb9325c529b7798b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb9325c529b7798b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb9325c529b7798b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb9325c529b7798b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb9325c529b7798b)]
    fn reference_cb9325c529b7798b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb9325c529b7798b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e09515a9efdf4ef8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E09515A9EFDF4EF8,
        GROUP_NAME,
        "count_rust_1_9_0_9_e09515a9efdf4ef8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e09515a9efdf4ef8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e09515a9efdf4ef8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e09515a9efdf4ef8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e09515a9efdf4ef8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e09515a9efdf4ef8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e09515a9efdf4ef8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e09515a9efdf4ef8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e09515a9efdf4ef8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e09515a9efdf4ef8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e09515a9efdf4ef8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e09515a9efdf4ef8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e09515a9efdf4ef8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e09515a9efdf4ef8)]
    fn rust_e09515a9efdf4ef8(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e09515a9efdf4ef8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e09515a9efdf4ef8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E09515A9EFDF4EF8,
        GROUP_NAME,
        "count_rust_1_9_0_9_e09515a9efdf4ef8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e09515a9efdf4ef8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e09515a9efdf4ef8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e09515a9efdf4ef8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e09515a9efdf4ef8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e09515a9efdf4ef8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e09515a9efdf4ef8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e09515a9efdf4ef8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e09515a9efdf4ef8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e09515a9efdf4ef8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e09515a9efdf4ef8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e09515a9efdf4ef8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e09515a9efdf4ef8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e09515a9efdf4ef8)]
    fn reference_e09515a9efdf4ef8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e09515a9efdf4ef8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd1658d43d1ae518(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD1658D43D1AE518,
        GROUP_NAME,
        "count_rust_0_9a_f_2_bd1658d43d1ae518"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd1658d43d1ae518)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd1658d43d1ae518)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd1658d43d1ae518)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd1658d43d1ae518)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd1658d43d1ae518)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd1658d43d1ae518)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd1658d43d1ae518)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd1658d43d1ae518)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd1658d43d1ae518)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd1658d43d1ae518)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd1658d43d1ae518)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd1658d43d1ae518)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd1658d43d1ae518)]
    fn rust_bd1658d43d1ae518(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd1658d43d1ae518"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd1658d43d1ae518(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD1658D43D1AE518,
        GROUP_NAME,
        "count_rust_0_9a_f_2_bd1658d43d1ae518"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd1658d43d1ae518)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd1658d43d1ae518)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd1658d43d1ae518)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd1658d43d1ae518)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd1658d43d1ae518)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd1658d43d1ae518)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd1658d43d1ae518)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd1658d43d1ae518)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd1658d43d1ae518)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd1658d43d1ae518)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd1658d43d1ae518)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd1658d43d1ae518)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd1658d43d1ae518)]
    fn reference_bd1658d43d1ae518(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd1658d43d1ae518"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d648b3d44667f274(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D648B3D44667F274, GROUP_NAME, "count_rust_0_9_d648b3d44667f274")]
    #[bench::empty(args = (0usize), setup = setup_rust_d648b3d44667f274)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d648b3d44667f274)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d648b3d44667f274)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d648b3d44667f274)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d648b3d44667f274)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d648b3d44667f274)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d648b3d44667f274)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d648b3d44667f274)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d648b3d44667f274)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d648b3d44667f274)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d648b3d44667f274)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d648b3d44667f274)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d648b3d44667f274)]
    fn rust_d648b3d44667f274(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d648b3d44667f274"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d648b3d44667f274(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D648B3D44667F274,
        GROUP_NAME,
        "count_rust_0_9_d648b3d44667f274"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d648b3d44667f274)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d648b3d44667f274)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d648b3d44667f274)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d648b3d44667f274)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d648b3d44667f274)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d648b3d44667f274)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d648b3d44667f274)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d648b3d44667f274)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d648b3d44667f274)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d648b3d44667f274)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d648b3d44667f274)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d648b3d44667f274)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d648b3d44667f274)]
    fn reference_d648b3d44667f274(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d648b3d44667f274"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd4f0d3c6335d61c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD4F0D3C6335D61C,
        GROUP_NAME,
        "count_rust_0_9a_f_28_bd4f0d3c6335d61c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd4f0d3c6335d61c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd4f0d3c6335d61c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd4f0d3c6335d61c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd4f0d3c6335d61c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd4f0d3c6335d61c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd4f0d3c6335d61c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd4f0d3c6335d61c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd4f0d3c6335d61c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd4f0d3c6335d61c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd4f0d3c6335d61c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd4f0d3c6335d61c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd4f0d3c6335d61c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd4f0d3c6335d61c)]
    fn rust_bd4f0d3c6335d61c(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd4f0d3c6335d61c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd4f0d3c6335d61c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD4F0D3C6335D61C,
        GROUP_NAME,
        "count_rust_0_9a_f_28_bd4f0d3c6335d61c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd4f0d3c6335d61c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd4f0d3c6335d61c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd4f0d3c6335d61c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd4f0d3c6335d61c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd4f0d3c6335d61c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd4f0d3c6335d61c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd4f0d3c6335d61c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd4f0d3c6335d61c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd4f0d3c6335d61c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd4f0d3c6335d61c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd4f0d3c6335d61c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd4f0d3c6335d61c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd4f0d3c6335d61c)]
    fn reference_bd4f0d3c6335d61c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd4f0d3c6335d61c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c715161a1149b12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0C715161A1149B12,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_0c715161a1149b12"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0c715161a1149b12)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c715161a1149b12)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c715161a1149b12)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c715161a1149b12)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c715161a1149b12)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c715161a1149b12)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c715161a1149b12)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c715161a1149b12)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c715161a1149b12)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c715161a1149b12)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c715161a1149b12)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c715161a1149b12)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c715161a1149b12)]
    fn rust_0c715161a1149b12(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c715161a1149b12"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c715161a1149b12(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C715161A1149B12,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_0c715161a1149b12"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c715161a1149b12)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c715161a1149b12)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c715161a1149b12)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c715161a1149b12)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c715161a1149b12)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c715161a1149b12)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c715161a1149b12)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c715161a1149b12)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c715161a1149b12)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c715161a1149b12)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c715161a1149b12)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c715161a1149b12)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c715161a1149b12)]
    fn reference_0c715161a1149b12(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c715161a1149b12"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e40a3e74244eaf16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E40A3E74244EAF16,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_e40a3e74244eaf16"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e40a3e74244eaf16)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e40a3e74244eaf16)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e40a3e74244eaf16)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e40a3e74244eaf16)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e40a3e74244eaf16)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e40a3e74244eaf16)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e40a3e74244eaf16)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e40a3e74244eaf16)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e40a3e74244eaf16)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e40a3e74244eaf16)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e40a3e74244eaf16)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e40a3e74244eaf16)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e40a3e74244eaf16)]
    fn rust_e40a3e74244eaf16(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e40a3e74244eaf16"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e40a3e74244eaf16(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E40A3E74244EAF16,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_e40a3e74244eaf16"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e40a3e74244eaf16)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e40a3e74244eaf16)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e40a3e74244eaf16)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e40a3e74244eaf16)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e40a3e74244eaf16)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e40a3e74244eaf16)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e40a3e74244eaf16)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e40a3e74244eaf16)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e40a3e74244eaf16)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e40a3e74244eaf16)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e40a3e74244eaf16)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e40a3e74244eaf16)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e40a3e74244eaf16)]
    fn reference_e40a3e74244eaf16(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e40a3e74244eaf16"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37e3b4c353eaeeee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_37E3B4C353EAEEEE,
        GROUP_NAME,
        "count_rust_pattern_37e3b4c353eaeeee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_37e3b4c353eaeeee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37e3b4c353eaeeee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37e3b4c353eaeeee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37e3b4c353eaeeee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37e3b4c353eaeeee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37e3b4c353eaeeee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37e3b4c353eaeeee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37e3b4c353eaeeee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37e3b4c353eaeeee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37e3b4c353eaeeee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37e3b4c353eaeeee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37e3b4c353eaeeee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37e3b4c353eaeeee)]
    fn rust_37e3b4c353eaeeee(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37e3b4c353eaeeee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37e3b4c353eaeeee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37E3B4C353EAEEEE,
        GROUP_NAME,
        "count_rust_pattern_37e3b4c353eaeeee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37e3b4c353eaeeee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37e3b4c353eaeeee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37e3b4c353eaeeee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37e3b4c353eaeeee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37e3b4c353eaeeee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37e3b4c353eaeeee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37e3b4c353eaeeee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37e3b4c353eaeeee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37e3b4c353eaeeee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37e3b4c353eaeeee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37e3b4c353eaeeee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37e3b4c353eaeeee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37e3b4c353eaeeee)]
    fn reference_37e3b4c353eaeeee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37e3b4c353eaeeee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_37e3b7c353eaf407(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_37E3B7C353EAF407,
        GROUP_NAME,
        "count_rust_pattern_37e3b7c353eaf407"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_37e3b7c353eaf407)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_37e3b7c353eaf407)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_37e3b7c353eaf407)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_37e3b7c353eaf407)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_37e3b7c353eaf407)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_37e3b7c353eaf407)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_37e3b7c353eaf407)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_37e3b7c353eaf407)]
    #[bench::space_run(args = (8usize), setup = setup_rust_37e3b7c353eaf407)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_37e3b7c353eaf407)]
    #[bench::alternating(args = (10usize), setup = setup_rust_37e3b7c353eaf407)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_37e3b7c353eaf407)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_37e3b7c353eaf407)]
    fn rust_37e3b7c353eaf407(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_37e3b7c353eaf407"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_37e3b7c353eaf407(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_37E3B7C353EAF407,
        GROUP_NAME,
        "count_rust_pattern_37e3b7c353eaf407"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_37e3b7c353eaf407)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_37e3b7c353eaf407)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_37e3b7c353eaf407)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_37e3b7c353eaf407)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_37e3b7c353eaf407)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_37e3b7c353eaf407)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_37e3b7c353eaf407)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_37e3b7c353eaf407)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_37e3b7c353eaf407)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_37e3b7c353eaf407)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_37e3b7c353eaf407)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_37e3b7c353eaf407)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_37e3b7c353eaf407)]
    fn reference_37e3b7c353eaf407(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_37e3b7c353eaf407"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_83fab3d9bc48e597(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_83FAB3D9BC48E597,
        GROUP_NAME,
        "count_rust_a_za_z0_9_83fab3d9bc48e597"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_83fab3d9bc48e597)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_83fab3d9bc48e597)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_83fab3d9bc48e597)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_83fab3d9bc48e597)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_83fab3d9bc48e597)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_83fab3d9bc48e597)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_83fab3d9bc48e597)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_83fab3d9bc48e597)]
    #[bench::space_run(args = (8usize), setup = setup_rust_83fab3d9bc48e597)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_83fab3d9bc48e597)]
    #[bench::alternating(args = (10usize), setup = setup_rust_83fab3d9bc48e597)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_83fab3d9bc48e597)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_83fab3d9bc48e597)]
    fn rust_83fab3d9bc48e597(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_83fab3d9bc48e597"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_83fab3d9bc48e597(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_83FAB3D9BC48E597,
        GROUP_NAME,
        "count_rust_a_za_z0_9_83fab3d9bc48e597"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_83fab3d9bc48e597)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_83fab3d9bc48e597)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_83fab3d9bc48e597)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_83fab3d9bc48e597)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_83fab3d9bc48e597)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_83fab3d9bc48e597)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_83fab3d9bc48e597)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_83fab3d9bc48e597)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_83fab3d9bc48e597)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_83fab3d9bc48e597)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_83fab3d9bc48e597)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_83fab3d9bc48e597)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_83fab3d9bc48e597)]
    fn reference_83fab3d9bc48e597(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_83fab3d9bc48e597"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_64fe81e069dbd19f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_64FE81E069DBD19F,
        GROUP_NAME,
        "count_rust_pattern_64fe81e069dbd19f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_64fe81e069dbd19f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_64fe81e069dbd19f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_64fe81e069dbd19f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_64fe81e069dbd19f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_64fe81e069dbd19f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_64fe81e069dbd19f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_64fe81e069dbd19f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_64fe81e069dbd19f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_64fe81e069dbd19f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_64fe81e069dbd19f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_64fe81e069dbd19f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_64fe81e069dbd19f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_64fe81e069dbd19f)]
    fn rust_64fe81e069dbd19f(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_64fe81e069dbd19f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_64fe81e069dbd19f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_64FE81E069DBD19F,
        GROUP_NAME,
        "count_rust_pattern_64fe81e069dbd19f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_64fe81e069dbd19f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_64fe81e069dbd19f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_64fe81e069dbd19f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_64fe81e069dbd19f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_64fe81e069dbd19f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_64fe81e069dbd19f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_64fe81e069dbd19f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_64fe81e069dbd19f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_64fe81e069dbd19f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_64fe81e069dbd19f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_64fe81e069dbd19f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_64fe81e069dbd19f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_64fe81e069dbd19f)]
    fn reference_64fe81e069dbd19f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_64fe81e069dbd19f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29360417f36f0887(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_29360417F36F0887,
        GROUP_NAME,
        "count_rust_users_a_z_a_29360417f36f0887"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_29360417f36f0887)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29360417f36f0887)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29360417f36f0887)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29360417f36f0887)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29360417f36f0887)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29360417f36f0887)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29360417f36f0887)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29360417f36f0887)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29360417f36f0887)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29360417f36f0887)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29360417f36f0887)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29360417f36f0887)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29360417f36f0887)]
    fn rust_29360417f36f0887(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29360417f36f0887"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29360417f36f0887(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29360417F36F0887,
        GROUP_NAME,
        "count_rust_users_a_z_a_29360417f36f0887"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29360417f36f0887)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29360417f36f0887)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29360417f36f0887)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29360417f36f0887)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29360417f36f0887)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29360417f36f0887)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29360417f36f0887)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29360417f36f0887)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29360417f36f0887)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29360417f36f0887)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29360417f36f0887)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29360417f36f0887)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29360417f36f0887)]
    fn reference_29360417f36f0887(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29360417f36f0887"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_88daf22cad24469f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_88DAF22CAD24469F,
        GROUP_NAME,
        "count_rust_a_za_z_1_88daf22cad24469f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_88daf22cad24469f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_88daf22cad24469f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_88daf22cad24469f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_88daf22cad24469f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_88daf22cad24469f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_88daf22cad24469f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_88daf22cad24469f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_88daf22cad24469f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_88daf22cad24469f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_88daf22cad24469f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_88daf22cad24469f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_88daf22cad24469f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_88daf22cad24469f)]
    fn rust_88daf22cad24469f(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_88daf22cad24469f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_88daf22cad24469f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_88DAF22CAD24469F,
        GROUP_NAME,
        "count_rust_a_za_z_1_88daf22cad24469f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_88daf22cad24469f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_88daf22cad24469f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_88daf22cad24469f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_88daf22cad24469f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_88daf22cad24469f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_88daf22cad24469f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_88daf22cad24469f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_88daf22cad24469f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_88daf22cad24469f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_88daf22cad24469f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_88daf22cad24469f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_88daf22cad24469f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_88daf22cad24469f)]
    fn reference_88daf22cad24469f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_88daf22cad24469f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09f428a23d979f8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09F428A23D979F8B,
        GROUP_NAME,
        "count_rust_xmx_0_9_kkmmggtt_09f428a23d979f8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09f428a23d979f8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09f428a23d979f8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09f428a23d979f8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09f428a23d979f8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09f428a23d979f8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09f428a23d979f8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09f428a23d979f8b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09f428a23d979f8b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09f428a23d979f8b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09f428a23d979f8b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09f428a23d979f8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09f428a23d979f8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09f428a23d979f8b)]
    fn rust_09f428a23d979f8b(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09f428a23d979f8b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09f428a23d979f8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09F428A23D979F8B,
        GROUP_NAME,
        "count_rust_xmx_0_9_kkmmggtt_09f428a23d979f8b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09f428a23d979f8b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09f428a23d979f8b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09f428a23d979f8b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09f428a23d979f8b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09f428a23d979f8b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09f428a23d979f8b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09f428a23d979f8b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09f428a23d979f8b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09f428a23d979f8b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09f428a23d979f8b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09f428a23d979f8b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09f428a23d979f8b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09f428a23d979f8b)]
    fn reference_09f428a23d979f8b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09f428a23d979f8b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_43562b31bead7178(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_43562B31BEAD7178,
        GROUP_NAME,
        "count_rust_tzdata_ver_0_9_43562b31bead7178"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_43562b31bead7178)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43562b31bead7178)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43562b31bead7178)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43562b31bead7178)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43562b31bead7178)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43562b31bead7178)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43562b31bead7178)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43562b31bead7178)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43562b31bead7178)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43562b31bead7178)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43562b31bead7178)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43562b31bead7178)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43562b31bead7178)]
    fn rust_43562b31bead7178(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43562b31bead7178"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43562b31bead7178(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43562B31BEAD7178,
        GROUP_NAME,
        "count_rust_tzdata_ver_0_9_43562b31bead7178"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43562b31bead7178)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43562b31bead7178)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43562b31bead7178)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43562b31bead7178)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43562b31bead7178)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43562b31bead7178)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43562b31bead7178)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43562b31bead7178)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43562b31bead7178)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43562b31bead7178)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43562b31bead7178)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43562b31bead7178)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43562b31bead7178)]
    fn reference_43562b31bead7178(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43562b31bead7178"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca80017a63359af5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA80017A63359AF5,
        GROUP_NAME,
        "count_rust_job_0_9_0_ca80017a63359af5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca80017a63359af5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca80017a63359af5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca80017a63359af5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca80017a63359af5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca80017a63359af5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca80017a63359af5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca80017a63359af5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca80017a63359af5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca80017a63359af5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca80017a63359af5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca80017a63359af5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca80017a63359af5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca80017a63359af5)]
    fn rust_ca80017a63359af5(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca80017a63359af5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca80017a63359af5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA80017A63359AF5,
        GROUP_NAME,
        "count_rust_job_0_9_0_ca80017a63359af5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca80017a63359af5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca80017a63359af5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca80017a63359af5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca80017a63359af5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca80017a63359af5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca80017a63359af5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca80017a63359af5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca80017a63359af5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca80017a63359af5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca80017a63359af5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca80017a63359af5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca80017a63359af5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca80017a63359af5)]
    fn reference_ca80017a63359af5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca80017a63359af5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7e57a6dde84c3e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7E57A6DDE84C3E4,
        GROUP_NAME,
        "count_rust_x_0_9a_fa_f7e57a6dde84c3e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7e57a6dde84c3e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7e57a6dde84c3e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7e57a6dde84c3e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7e57a6dde84c3e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7e57a6dde84c3e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7e57a6dde84c3e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7e57a6dde84c3e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7e57a6dde84c3e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7e57a6dde84c3e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7e57a6dde84c3e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7e57a6dde84c3e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7e57a6dde84c3e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7e57a6dde84c3e4)]
    fn rust_f7e57a6dde84c3e4(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7e57a6dde84c3e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7e57a6dde84c3e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7E57A6DDE84C3E4,
        GROUP_NAME,
        "count_rust_x_0_9a_fa_f7e57a6dde84c3e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7e57a6dde84c3e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7e57a6dde84c3e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7e57a6dde84c3e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7e57a6dde84c3e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7e57a6dde84c3e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7e57a6dde84c3e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7e57a6dde84c3e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7e57a6dde84c3e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7e57a6dde84c3e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7e57a6dde84c3e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7e57a6dde84c3e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7e57a6dde84c3e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7e57a6dde84c3e4)]
    fn reference_f7e57a6dde84c3e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7e57a6dde84c3e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8a5a24ab99031042(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8A5A24AB99031042,
        GROUP_NAME,
        "count_rust_xmx_0_9_mmgg_8a5a24ab99031042"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8a5a24ab99031042)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8a5a24ab99031042)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8a5a24ab99031042)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8a5a24ab99031042)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8a5a24ab99031042)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8a5a24ab99031042)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8a5a24ab99031042)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8a5a24ab99031042)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8a5a24ab99031042)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8a5a24ab99031042)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8a5a24ab99031042)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8a5a24ab99031042)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8a5a24ab99031042)]
    fn rust_8a5a24ab99031042(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8a5a24ab99031042"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8a5a24ab99031042(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8A5A24AB99031042,
        GROUP_NAME,
        "count_rust_xmx_0_9_mmgg_8a5a24ab99031042"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8a5a24ab99031042)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8a5a24ab99031042)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8a5a24ab99031042)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8a5a24ab99031042)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8a5a24ab99031042)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8a5a24ab99031042)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8a5a24ab99031042)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8a5a24ab99031042)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8a5a24ab99031042)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8a5a24ab99031042)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8a5a24ab99031042)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8a5a24ab99031042)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8a5a24ab99031042)]
    fn reference_8a5a24ab99031042(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8a5a24ab99031042"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6bf0233f68b053b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6BF0233F68B053B2,
        GROUP_NAME,
        "count_rust_lint_a_z_6bf0233f68b053b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6bf0233f68b053b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6bf0233f68b053b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6bf0233f68b053b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6bf0233f68b053b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6bf0233f68b053b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6bf0233f68b053b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6bf0233f68b053b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6bf0233f68b053b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6bf0233f68b053b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6bf0233f68b053b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6bf0233f68b053b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6bf0233f68b053b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6bf0233f68b053b2)]
    fn rust_6bf0233f68b053b2(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6bf0233f68b053b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6bf0233f68b053b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BF0233F68B053B2,
        GROUP_NAME,
        "count_rust_lint_a_z_6bf0233f68b053b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6bf0233f68b053b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6bf0233f68b053b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6bf0233f68b053b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6bf0233f68b053b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6bf0233f68b053b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6bf0233f68b053b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6bf0233f68b053b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6bf0233f68b053b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6bf0233f68b053b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6bf0233f68b053b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6bf0233f68b053b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6bf0233f68b053b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6bf0233f68b053b2)]
    fn reference_6bf0233f68b053b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6bf0233f68b053b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_56234f2b6a48ee34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_56234F2B6A48EE34,
        GROUP_NAME,
        "count_rust_0_9a_za_z_56234f2b6a48ee34"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_56234f2b6a48ee34)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_56234f2b6a48ee34)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_56234f2b6a48ee34)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_56234f2b6a48ee34)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_56234f2b6a48ee34)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_56234f2b6a48ee34)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_56234f2b6a48ee34)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_56234f2b6a48ee34)]
    #[bench::space_run(args = (8usize), setup = setup_rust_56234f2b6a48ee34)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_56234f2b6a48ee34)]
    #[bench::alternating(args = (10usize), setup = setup_rust_56234f2b6a48ee34)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_56234f2b6a48ee34)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_56234f2b6a48ee34)]
    fn rust_56234f2b6a48ee34(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_56234f2b6a48ee34"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56234f2b6a48ee34(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56234F2B6A48EE34,
        GROUP_NAME,
        "count_rust_0_9a_za_z_56234f2b6a48ee34"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56234f2b6a48ee34)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56234f2b6a48ee34)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56234f2b6a48ee34)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56234f2b6a48ee34)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56234f2b6a48ee34)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56234f2b6a48ee34)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56234f2b6a48ee34)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56234f2b6a48ee34)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56234f2b6a48ee34)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56234f2b6a48ee34)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56234f2b6a48ee34)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56234f2b6a48ee34)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56234f2b6a48ee34)]
    fn reference_56234f2b6a48ee34(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56234f2b6a48ee34"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_637ba19c4bfe9aeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_637BA19C4BFE9AEB,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_637ba19c4bfe9aeb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_637ba19c4bfe9aeb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_637ba19c4bfe9aeb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_637ba19c4bfe9aeb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_637ba19c4bfe9aeb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_637ba19c4bfe9aeb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_637ba19c4bfe9aeb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_637ba19c4bfe9aeb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_637ba19c4bfe9aeb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_637ba19c4bfe9aeb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_637ba19c4bfe9aeb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_637ba19c4bfe9aeb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_637ba19c4bfe9aeb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_637ba19c4bfe9aeb)]
    fn rust_637ba19c4bfe9aeb(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_637ba19c4bfe9aeb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_637ba19c4bfe9aeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_637BA19C4BFE9AEB,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_637ba19c4bfe9aeb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_637ba19c4bfe9aeb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_637ba19c4bfe9aeb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_637ba19c4bfe9aeb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_637ba19c4bfe9aeb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_637ba19c4bfe9aeb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_637ba19c4bfe9aeb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_637ba19c4bfe9aeb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_637ba19c4bfe9aeb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_637ba19c4bfe9aeb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_637ba19c4bfe9aeb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_637ba19c4bfe9aeb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_637ba19c4bfe9aeb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_637ba19c4bfe9aeb)]
    fn reference_637ba19c4bfe9aeb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_637ba19c4bfe9aeb"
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
                criterion::BenchmarkId::new(RUST_7F1A31A33FD86343.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f1a31a33fd86343(regime);
                    bencher.iter(|| rust_7f1a31a33fd86343(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F1A31A33FD86343.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f1a31a33fd86343(regime);
                    bencher.iter(|| reference_7f1a31a33fd86343(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_32E7D2720F3A1B0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_32e7d2720f3a1b0b(regime);
                    bencher.iter(|| rust_32e7d2720f3a1b0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_32E7D2720F3A1B0B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_32e7d2720f3a1b0b(regime);
                    bencher.iter(|| reference_32e7d2720f3a1b0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F51404D6250D15A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f51404d6250d15a7(regime);
                    bencher.iter(|| rust_f51404d6250d15a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F51404D6250D15A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f51404d6250d15a7(regime);
                    bencher.iter(|| reference_f51404d6250d15a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E7E29EFE068388C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e7e29efe068388c0(regime);
                    bencher.iter(|| rust_e7e29efe068388c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E7E29EFE068388C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e7e29efe068388c0(regime);
                    bencher.iter(|| reference_e7e29efe068388c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B54353FE02EEC3B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b54353fe02eec3b1(regime);
                    bencher.iter(|| rust_b54353fe02eec3b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B54353FE02EEC3B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b54353fe02eec3b1(regime);
                    bencher.iter(|| reference_b54353fe02eec3b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6D019E968C33EC26.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6d019e968c33ec26(regime);
                    bencher.iter(|| rust_6d019e968c33ec26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6D019E968C33EC26.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6d019e968c33ec26(regime);
                    bencher.iter(|| reference_6d019e968c33ec26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7915BAEC85071EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7915baec85071eb(regime);
                    bencher.iter(|| rust_a7915baec85071eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7915BAEC85071EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7915baec85071eb(regime);
                    bencher.iter(|| reference_a7915baec85071eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3F75FFAF5D0FE7D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3f75ffaf5d0fe7d0(regime);
                    bencher.iter(|| rust_3f75ffaf5d0fe7d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3F75FFAF5D0FE7D0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3f75ffaf5d0fe7d0(regime);
                    bencher.iter(|| reference_3f75ffaf5d0fe7d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_22C919A7F0D06575.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_22c919a7f0d06575(regime);
                    bencher.iter(|| rust_22c919a7f0d06575(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_22C919A7F0D06575.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_22c919a7f0d06575(regime);
                    bencher.iter(|| reference_22c919a7f0d06575(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0E65BD4322F8054.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0e65bd4322f8054(regime);
                    bencher.iter(|| rust_a0e65bd4322f8054(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0E65BD4322F8054.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0e65bd4322f8054(regime);
                    bencher.iter(|| reference_a0e65bd4322f8054(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C7A3E91CB97F33DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c7a3e91cb97f33de(regime);
                    bencher.iter(|| rust_c7a3e91cb97f33de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C7A3E91CB97F33DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c7a3e91cb97f33de(regime);
                    bencher.iter(|| reference_c7a3e91cb97f33de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CB9325C529B7798B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb9325c529b7798b(regime);
                    bencher.iter(|| rust_cb9325c529b7798b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB9325C529B7798B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb9325c529b7798b(regime);
                    bencher.iter(|| reference_cb9325c529b7798b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E09515A9EFDF4EF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e09515a9efdf4ef8(regime);
                    bencher.iter(|| rust_e09515a9efdf4ef8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E09515A9EFDF4EF8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e09515a9efdf4ef8(regime);
                    bencher.iter(|| reference_e09515a9efdf4ef8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD1658D43D1AE518.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd1658d43d1ae518(regime);
                    bencher.iter(|| rust_bd1658d43d1ae518(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD1658D43D1AE518.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd1658d43d1ae518(regime);
                    bencher.iter(|| reference_bd1658d43d1ae518(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D648B3D44667F274.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d648b3d44667f274(regime);
                    bencher.iter(|| rust_d648b3d44667f274(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D648B3D44667F274.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d648b3d44667f274(regime);
                    bencher.iter(|| reference_d648b3d44667f274(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD4F0D3C6335D61C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd4f0d3c6335d61c(regime);
                    bencher.iter(|| rust_bd4f0d3c6335d61c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD4F0D3C6335D61C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd4f0d3c6335d61c(regime);
                    bencher.iter(|| reference_bd4f0d3c6335d61c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C715161A1149B12.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c715161a1149b12(regime);
                    bencher.iter(|| rust_0c715161a1149b12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C715161A1149B12.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c715161a1149b12(regime);
                    bencher.iter(|| reference_0c715161a1149b12(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E40A3E74244EAF16.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e40a3e74244eaf16(regime);
                    bencher.iter(|| rust_e40a3e74244eaf16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E40A3E74244EAF16.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e40a3e74244eaf16(regime);
                    bencher.iter(|| reference_e40a3e74244eaf16(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37E3B4C353EAEEEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37e3b4c353eaeeee(regime);
                    bencher.iter(|| rust_37e3b4c353eaeeee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37E3B4C353EAEEEE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37e3b4c353eaeeee(regime);
                    bencher.iter(|| reference_37e3b4c353eaeeee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_37E3B7C353EAF407.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_37e3b7c353eaf407(regime);
                    bencher.iter(|| rust_37e3b7c353eaf407(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_37E3B7C353EAF407.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_37e3b7c353eaf407(regime);
                    bencher.iter(|| reference_37e3b7c353eaf407(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_83FAB3D9BC48E597.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_83fab3d9bc48e597(regime);
                    bencher.iter(|| rust_83fab3d9bc48e597(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_83FAB3D9BC48E597.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_83fab3d9bc48e597(regime);
                    bencher.iter(|| reference_83fab3d9bc48e597(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_64FE81E069DBD19F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_64fe81e069dbd19f(regime);
                    bencher.iter(|| rust_64fe81e069dbd19f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_64FE81E069DBD19F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_64fe81e069dbd19f(regime);
                    bencher.iter(|| reference_64fe81e069dbd19f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29360417F36F0887.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29360417f36f0887(regime);
                    bencher.iter(|| rust_29360417f36f0887(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29360417F36F0887.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29360417f36f0887(regime);
                    bencher.iter(|| reference_29360417f36f0887(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_88DAF22CAD24469F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_88daf22cad24469f(regime);
                    bencher.iter(|| rust_88daf22cad24469f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_88DAF22CAD24469F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_88daf22cad24469f(regime);
                    bencher.iter(|| reference_88daf22cad24469f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09F428A23D979F8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09f428a23d979f8b(regime);
                    bencher.iter(|| rust_09f428a23d979f8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09F428A23D979F8B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09f428a23d979f8b(regime);
                    bencher.iter(|| reference_09f428a23d979f8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_43562B31BEAD7178.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43562b31bead7178(regime);
                    bencher.iter(|| rust_43562b31bead7178(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43562B31BEAD7178.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43562b31bead7178(regime);
                    bencher.iter(|| reference_43562b31bead7178(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA80017A63359AF5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca80017a63359af5(regime);
                    bencher.iter(|| rust_ca80017a63359af5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA80017A63359AF5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca80017a63359af5(regime);
                    bencher.iter(|| reference_ca80017a63359af5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7E57A6DDE84C3E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7e57a6dde84c3e4(regime);
                    bencher.iter(|| rust_f7e57a6dde84c3e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7E57A6DDE84C3E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7e57a6dde84c3e4(regime);
                    bencher.iter(|| reference_f7e57a6dde84c3e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8A5A24AB99031042.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8a5a24ab99031042(regime);
                    bencher.iter(|| rust_8a5a24ab99031042(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8A5A24AB99031042.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8a5a24ab99031042(regime);
                    bencher.iter(|| reference_8a5a24ab99031042(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BF0233F68B053B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6bf0233f68b053b2(regime);
                    bencher.iter(|| rust_6bf0233f68b053b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BF0233F68B053B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6bf0233f68b053b2(regime);
                    bencher.iter(|| reference_6bf0233f68b053b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_56234F2B6A48EE34.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_56234f2b6a48ee34(regime);
                    bencher.iter(|| rust_56234f2b6a48ee34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56234F2B6A48EE34.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56234f2b6a48ee34(regime);
                    bencher.iter(|| reference_56234f2b6a48ee34(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_637BA19C4BFE9AEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_637ba19c4bfe9aeb(regime);
                    bencher.iter(|| rust_637ba19c4bfe9aeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_637BA19C4BFE9AEB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_637ba19c4bfe9aeb(regime);
                    bencher.iter(|| reference_637ba19c4bfe9aeb(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_7F1A31A33FD86343 , REFERENCE_7F1A31A33FD86343 , RUST_32E7D2720F3A1B0B , REFERENCE_32E7D2720F3A1B0B , RUST_F51404D6250D15A7 , REFERENCE_F51404D6250D15A7 , RUST_E7E29EFE068388C0 , REFERENCE_E7E29EFE068388C0 , RUST_B54353FE02EEC3B1 , REFERENCE_B54353FE02EEC3B1 , RUST_6D019E968C33EC26 , REFERENCE_6D019E968C33EC26 , RUST_A7915BAEC85071EB , REFERENCE_A7915BAEC85071EB , RUST_3F75FFAF5D0FE7D0 , REFERENCE_3F75FFAF5D0FE7D0 , RUST_22C919A7F0D06575 , REFERENCE_22C919A7F0D06575 , RUST_A0E65BD4322F8054 , REFERENCE_A0E65BD4322F8054 , RUST_C7A3E91CB97F33DE , REFERENCE_C7A3E91CB97F33DE , RUST_CB9325C529B7798B , REFERENCE_CB9325C529B7798B , RUST_E09515A9EFDF4EF8 , REFERENCE_E09515A9EFDF4EF8 , RUST_BD1658D43D1AE518 , REFERENCE_BD1658D43D1AE518 , RUST_D648B3D44667F274 , REFERENCE_D648B3D44667F274 , RUST_BD4F0D3C6335D61C , REFERENCE_BD4F0D3C6335D61C , RUST_0C715161A1149B12 , REFERENCE_0C715161A1149B12 , RUST_E40A3E74244EAF16 , REFERENCE_E40A3E74244EAF16 , RUST_37E3B4C353EAEEEE , REFERENCE_37E3B4C353EAEEEE , RUST_37E3B7C353EAF407 , REFERENCE_37E3B7C353EAF407 , RUST_83FAB3D9BC48E597 , REFERENCE_83FAB3D9BC48E597 , RUST_64FE81E069DBD19F , REFERENCE_64FE81E069DBD19F , RUST_29360417F36F0887 , REFERENCE_29360417F36F0887 , RUST_88DAF22CAD24469F , REFERENCE_88DAF22CAD24469F , RUST_09F428A23D979F8B , REFERENCE_09F428A23D979F8B , RUST_43562B31BEAD7178 , REFERENCE_43562B31BEAD7178 , RUST_CA80017A63359AF5 , REFERENCE_CA80017A63359AF5 , RUST_F7E57A6DDE84C3E4 , REFERENCE_F7E57A6DDE84C3E4 , RUST_8A5A24AB99031042 , REFERENCE_8A5A24AB99031042 , RUST_6BF0233F68B053B2 , REFERENCE_6BF0233F68B053B2 , RUST_56234F2B6A48EE34 , REFERENCE_56234F2B6A48EE34 , RUST_637BA19C4BFE9AEB , REFERENCE_637BA19C4BFE9AEB] , } , } ,);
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
