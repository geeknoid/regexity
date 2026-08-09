//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_alternation_unicode_001";
regexity::regex!(
    Native0,
    "@return\\s+an? (\\S+) (that |describing |containing |of |with |whose |which )",
    dialect = Java
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "@return\\s+an? (\\S+) (that |describing |containing |of |with |whose |which )",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "waiting for .+ to release lock on (?:<(.+?)>|(\\S+))",
    dialect = Java
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "waiting for .+ to release lock on (?:<(.+?)>|(\\S+))",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "\\\\u+(00[0-1][\\dA-Fa-f]|00[8-9][\\dA-Fa-f]|00[aA][dD]|034[fF]|070[fF]|180[eE]|200[b-fB-F]|202[a-eA-E]|206[0-4a-fA-F]|[fF]{3}[9a-bA-B]|[fF][eE][fF]{2})",
    dialect = Java
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "\\\\u+(00[0-1][\\dA-Fa-f]|00[8-9][\\dA-Fa-f]|00[aA][dD]|034[fF]|070[fF]|180[eE]|200[b-fB-F]|202[a-eA-E]|206[0-4a-fA-F]|[fF]{3}[9a-bA-B]|[fF][eE][fF]{2})",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "- locked (?:<(.+?)>|(\\S+))", dialect = Java);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "- locked (?:<(.+?)>|(\\S+))", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "(?i)(?:java|openjdk) version \"([0-9.]+).*\".*",
    dialect = Java
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "(?i)(?:java|openjdk) version \"([0-9.]+).*\".*",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(?:\n\\s*\\*|;|,|–|—)\\s+(\\S+) (iff?\\s|when\\s|otherwise|in case of|in the case of)",
    dialect = Java
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(?:\n\\s*\\*|;|,|–|—)\\s+(\\S+) (iff?\\s|when\\s|otherwise|in case of|in the case of)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(?:DataNodeVolume-|UndefinedDataNodeVolume)(.*)",
    dialect = Java
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "(?:DataNodeVolume-|UndefinedDataNodeVolume)(.*)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(?:classes/|lib/).*", dialect = Java);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(?:classes/|lib/).*", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(\\s+<\\s*)|(\\s*<\\s+)", dialect = Java);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(\\s+<\\s*)|(\\s*<\\s+)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(.*:woodstox-core:.*)|(.*:stax2-api:.*)",
    dialect = Java
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(.*:woodstox-core:.*)|(.*:stax2-api:.*)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "('([^']|'')*')|\\n", dialect = Java);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "('([^']|'')*')|\\n", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(\\\\.)|([?*]+)", dialect = Java);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(\\\\.)|([?*]+)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(N)|L(\\d+)|T(\\d+)|([+-]?\\d+)", dialect = Java);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(N)|L(\\d+)|T(\\d+)|([+-]?\\d+)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(?i)center|left|right|justify|char",
    dialect = Java
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(?i)center|left|right|justify|char", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(?i)baseline|bottom|middle|top", dialect = Java);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(?i)baseline|bottom|middle|top", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "#.*|\\s*", dialect = Java);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "#.*|\\s*", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(?:[\\p{L}\\p{N}\\\\\\.\\#@\\$%\\+&;\\-_~,\\?=/!]+|\\#(\\w)+)",
    dialect = Java
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(?:[\\p{L}\\p{N}\\\\\\.\\#@\\$%\\+&;\\-_~,\\?=/!]+|\\#(\\w)+)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "[^\\s\"]+|\"[^\"]*\"", dialect = Java);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "[^\\s\"]+|\"[^\"]*\"", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\d+|[^\\d]+", dialect = Java);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\d+|[^\\d]+", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "sun\\.|java\\.(lang|util|stream)\\.|jdk\\.internal\\.|org\\.jboss\\.(arquillian|logging|logmanager|threads).|org.apache.maven.surefire|org\\.xnio\\.|org\\.junit\\.|org\\.infinispan\\.(interceptors|cache|notifications\\.cachelistener)\\.|io\\.quarkus\\.|io\\.undertow\\.|picocli\\.|org.keycloak.testsuite.model.KeycloakModelTest\\.",
    dialect = Java
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "sun\\.|java\\.(lang|util|stream)\\.|jdk\\.internal\\.|org\\.jboss\\.(arquillian|logging|logmanager|threads).|org.apache.maven.surefire|org\\.xnio\\.|org\\.junit\\.|org\\.infinispan\\.(interceptors|cache|notifications\\.cachelistener)\\.|io\\.quarkus\\.|io\\.undertow\\.|picocli\\.|org.keycloak.testsuite.model.KeycloakModelTest\\.",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
static ENTRIES: [support::Entry; 20usize] = [
    support::Entry {
        local: 0usize,
        index: 4577usize,
        id: "d12964455b32a896",
        pattern: "@return\\s+an? (\\S+) (that |describing |containing |of |with |whose |which )",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/java/java-impl/src/com/intellij/codeInspection/javaDoc/MismatchedJavadocCodeInspection.java",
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
        index: 13899usize,
        id: "25795c71fe2046aa",
        pattern: "waiting for .+ to release lock on (?:<(.+?)>|(\\S+))",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/threadDumpParser/src/com/intellij/threadDumpParser/ThreadDumpParser.java",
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
        index: 7541usize,
        id: "742007e81f098916",
        pattern: "\\\\u+(00[0-1][\\dA-Fa-f]|00[8-9][\\dA-Fa-f]|00[aA][dD]|034[fF]|070[fF]|180[eE]|200[b-fB-F]|202[a-eA-E]|206[0-4a-fA-F]|[fF]{3}[9a-bA-B]|[fF][eE][fF]{2})",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/AvoidEscapedUnicodeCharactersCheck.java",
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
        index: 3292usize,
        id: "a630b8a5bea0f20e",
        pattern: "- locked (?:<(.+?)>|(\\S+))",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/threadDumpParser/src/com/intellij/threadDumpParser/ThreadDumpParser.java",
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
        index: 1449usize,
        id: "962ba563711291db",
        pattern: "(?i)(?:java|openjdk) version \"([0-9.]+).*\".*",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/slaves/ComputerLauncher.java",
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
        index: 835usize,
        id: "fd69bf22a3754607",
        pattern: "(?:\n\\s*\\*|;|,|–|—)\\s+(\\S+) (iff?\\s|when\\s|otherwise|in case of|in the case of)",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/java/java-impl/src/com/intellij/codeInspection/javaDoc/MismatchedJavadocCodeInspection.java",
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
        index: 907usize,
        id: "34e2d7ea889e31cf",
        pattern: "(?:DataNodeVolume-|UndefinedDataNodeVolume)(.*)",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-hdfs-project/hadoop-hdfs/src/main/java/org/apache/hadoop/hdfs/server/datanode/fsdataset/DataNodeVolumeMetrics.java",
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
        index: 1086usize,
        id: "f0c29fc888df9448",
        pattern: "(?:classes/|lib/).*",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-mapreduce-project/hadoop-mapreduce-client/hadoop-mapreduce-client-core/src/main/java/org/apache/hadoop/mapred/JobConf.java",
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
        index: 2835usize,
        id: "03be8592e19dd837",
        pattern: "(\\s+<\\s*)|(\\s*<\\s+)",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/server/src/main/java/org/elasticsearch/common/lucene/search/Queries.java",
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
        index: 665usize,
        id: "2379b5d6bf955461",
        pattern: "(.*:woodstox-core:.*)|(.*:stax2-api:.*)",
        engine: "Java Pattern",
        url: "https://github.com/apache/maven/blob/fc2cca364d269d77df24aea14ffcd92eba1105ad/src/graph/ReactorGraph.java",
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
        index: 531usize,
        id: "ed6b1072bbc4253c",
        pattern: "('([^']|'')*')|\\n",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-table/flink-table-api-java/src/main/java/org/apache/flink/table/operations/OperationUtils.java",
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
        index: 2701usize,
        id: "4abbf8ebd23b1271",
        pattern: "(\\\\.)|([?*]+)",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/server/src/main/java/org/elasticsearch/index/mapper/StringFieldType.java",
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
        index: 2038usize,
        id: "6f90664533e62313",
        pattern: "(N)|L(\\d+)|T(\\d+)|([+-]?\\d+)",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/db/compaction/UnifiedCompactionStrategy.java",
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
        index: 1588usize,
        id: "ec9cc1c286e91c4a",
        pattern: "(?i)center|left|right|justify|char",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/theme/KeycloakSanitizerPolicy.java",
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
        index: 1587usize,
        id: "7e667bac96dee1c6",
        pattern: "(?i)baseline|bottom|middle|top",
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
        index: 322usize,
        id: "3c99ff3c8ed75443",
        pattern: "#.*|\\s*",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/jenkins/security/ClassFilterImpl.java",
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
        index: 940usize,
        id: "a59a7d423fb929c2",
        pattern: "(?:[\\p{L}\\p{N}\\\\\\.\\#@\\$%\\+&;\\-_~,\\?=/!]+|\\#(\\w)+)",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/theme/KeycloakSanitizerPolicy.java",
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
        index: 6001usize,
        id: "5378f6a6a073561f",
        pattern: "[^\\s\"]+|\"[^\"]*\"",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.base/windows/classes/java/lang/ProcessImpl.java",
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
        index: 8040usize,
        id: "b62dc4bcd9ff4677",
        pattern: "\\d+|[^\\d]+",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/util-rt/src/com/intellij/util/text/VersionComparatorUtil.java",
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
        index: 13784usize,
        id: "08ac68f345f571ec",
        pattern: "sun\\.|java\\.(lang|util|stream)\\.|jdk\\.internal\\.|org\\.jboss\\.(arquillian|logging|logmanager|threads).|org.apache.maven.surefire|org\\.xnio\\.|org\\.junit\\.|org\\.infinispan\\.(interceptors|cache|notifications\\.cachelistener)\\.|io\\.quarkus\\.|io\\.undertow\\.|picocli\\.|org.keycloak.testsuite.model.KeycloakModelTest\\.",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/common/src/main/java/org/keycloak/common/util/StackUtil.java",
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
    fn setup_native_d12964455b32a896(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D12964455B32A896,
        GROUP_NAME,
        "count_java_return_s_an_s_d12964455b32a896"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d12964455b32a896)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d12964455b32a896)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d12964455b32a896)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d12964455b32a896)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d12964455b32a896)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d12964455b32a896)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d12964455b32a896)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d12964455b32a896)]
    #[bench::space_run(args = (8usize), setup = setup_native_d12964455b32a896)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d12964455b32a896)]
    #[bench::alternating(args = (10usize), setup = setup_native_d12964455b32a896)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d12964455b32a896)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d12964455b32a896)]
    fn native_d12964455b32a896(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d12964455b32a896"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d12964455b32a896(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D12964455B32A896,
        GROUP_NAME,
        "count_rust_return_s_an_s_d12964455b32a896"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d12964455b32a896)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d12964455b32a896)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d12964455b32a896)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d12964455b32a896)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d12964455b32a896)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d12964455b32a896)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d12964455b32a896)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d12964455b32a896)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d12964455b32a896)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d12964455b32a896)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d12964455b32a896)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d12964455b32a896)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d12964455b32a896)]
    fn rust_d12964455b32a896(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d12964455b32a896"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d12964455b32a896(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D12964455B32A896,
        GROUP_NAME,
        "count_rust_return_s_an_s_d12964455b32a896"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d12964455b32a896)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d12964455b32a896)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d12964455b32a896)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d12964455b32a896)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d12964455b32a896)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d12964455b32a896)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d12964455b32a896)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d12964455b32a896)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d12964455b32a896)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d12964455b32a896)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d12964455b32a896)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d12964455b32a896)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d12964455b32a896)]
    fn reference_d12964455b32a896(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d12964455b32a896"
        );
        std::hint::black_box(result)
    }
    fn setup_native_25795c71fe2046aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_25795C71FE2046AA,
        GROUP_NAME,
        "count_java_waiting_for_to_release_25795c71fe2046aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_25795c71fe2046aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_25795c71fe2046aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_25795c71fe2046aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_25795c71fe2046aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_25795c71fe2046aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_25795c71fe2046aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_25795c71fe2046aa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_25795c71fe2046aa)]
    #[bench::space_run(args = (8usize), setup = setup_native_25795c71fe2046aa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_25795c71fe2046aa)]
    #[bench::alternating(args = (10usize), setup = setup_native_25795c71fe2046aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_25795c71fe2046aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_25795c71fe2046aa)]
    fn native_25795c71fe2046aa(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_25795c71fe2046aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_25795c71fe2046aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_25795C71FE2046AA,
        GROUP_NAME,
        "count_rust_waiting_for_to_release_25795c71fe2046aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_25795c71fe2046aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_25795c71fe2046aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_25795c71fe2046aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_25795c71fe2046aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_25795c71fe2046aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_25795c71fe2046aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_25795c71fe2046aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_25795c71fe2046aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_25795c71fe2046aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_25795c71fe2046aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_25795c71fe2046aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_25795c71fe2046aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_25795c71fe2046aa)]
    fn rust_25795c71fe2046aa(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_25795c71fe2046aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_25795c71fe2046aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_25795C71FE2046AA,
        GROUP_NAME,
        "count_rust_waiting_for_to_release_25795c71fe2046aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_25795c71fe2046aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_25795c71fe2046aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_25795c71fe2046aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_25795c71fe2046aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_25795c71fe2046aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_25795c71fe2046aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_25795c71fe2046aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_25795c71fe2046aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_25795c71fe2046aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_25795c71fe2046aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_25795c71fe2046aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_25795c71fe2046aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_25795c71fe2046aa)]
    fn reference_25795c71fe2046aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_25795c71fe2046aa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_742007e81f098916(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_742007E81F098916,
        GROUP_NAME,
        "count_java_u_00_0_1_742007e81f098916"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_742007e81f098916)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_742007e81f098916)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_742007e81f098916)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_742007e81f098916)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_742007e81f098916)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_742007e81f098916)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_742007e81f098916)]
    #[bench::zero_run(args = (7usize), setup = setup_native_742007e81f098916)]
    #[bench::space_run(args = (8usize), setup = setup_native_742007e81f098916)]
    #[bench::newline_run(args = (9usize), setup = setup_native_742007e81f098916)]
    #[bench::alternating(args = (10usize), setup = setup_native_742007e81f098916)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_742007e81f098916)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_742007e81f098916)]
    fn native_742007e81f098916(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_742007e81f098916"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_742007e81f098916(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_742007E81F098916,
        GROUP_NAME,
        "count_rust_u_00_0_1_742007e81f098916"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_742007e81f098916)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_742007e81f098916)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_742007e81f098916)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_742007e81f098916)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_742007e81f098916)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_742007e81f098916)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_742007e81f098916)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_742007e81f098916)]
    #[bench::space_run(args = (8usize), setup = setup_rust_742007e81f098916)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_742007e81f098916)]
    #[bench::alternating(args = (10usize), setup = setup_rust_742007e81f098916)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_742007e81f098916)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_742007e81f098916)]
    fn rust_742007e81f098916(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_742007e81f098916"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_742007e81f098916(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_742007E81F098916,
        GROUP_NAME,
        "count_rust_u_00_0_1_742007e81f098916"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_742007e81f098916)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_742007e81f098916)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_742007e81f098916)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_742007e81f098916)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_742007e81f098916)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_742007e81f098916)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_742007e81f098916)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_742007e81f098916)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_742007e81f098916)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_742007e81f098916)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_742007e81f098916)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_742007e81f098916)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_742007e81f098916)]
    fn reference_742007e81f098916(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_742007e81f098916"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a630b8a5bea0f20e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A630B8A5BEA0F20E,
        GROUP_NAME,
        "count_java_locked_s_a630b8a5bea0f20e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a630b8a5bea0f20e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a630b8a5bea0f20e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a630b8a5bea0f20e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a630b8a5bea0f20e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a630b8a5bea0f20e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a630b8a5bea0f20e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a630b8a5bea0f20e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a630b8a5bea0f20e)]
    #[bench::space_run(args = (8usize), setup = setup_native_a630b8a5bea0f20e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a630b8a5bea0f20e)]
    #[bench::alternating(args = (10usize), setup = setup_native_a630b8a5bea0f20e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a630b8a5bea0f20e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a630b8a5bea0f20e)]
    fn native_a630b8a5bea0f20e(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a630b8a5bea0f20e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a630b8a5bea0f20e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A630B8A5BEA0F20E,
        GROUP_NAME,
        "count_rust_locked_s_a630b8a5bea0f20e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a630b8a5bea0f20e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a630b8a5bea0f20e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a630b8a5bea0f20e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a630b8a5bea0f20e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a630b8a5bea0f20e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a630b8a5bea0f20e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a630b8a5bea0f20e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a630b8a5bea0f20e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a630b8a5bea0f20e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a630b8a5bea0f20e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a630b8a5bea0f20e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a630b8a5bea0f20e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a630b8a5bea0f20e)]
    fn rust_a630b8a5bea0f20e(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a630b8a5bea0f20e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a630b8a5bea0f20e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A630B8A5BEA0F20E,
        GROUP_NAME,
        "count_rust_locked_s_a630b8a5bea0f20e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a630b8a5bea0f20e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a630b8a5bea0f20e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a630b8a5bea0f20e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a630b8a5bea0f20e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a630b8a5bea0f20e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a630b8a5bea0f20e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a630b8a5bea0f20e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a630b8a5bea0f20e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a630b8a5bea0f20e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a630b8a5bea0f20e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a630b8a5bea0f20e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a630b8a5bea0f20e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a630b8a5bea0f20e)]
    fn reference_a630b8a5bea0f20e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a630b8a5bea0f20e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_962ba563711291db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_962BA563711291DB,
        GROUP_NAME,
        "count_java_i_java_openjdk_version_962ba563711291db"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_962ba563711291db)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_962ba563711291db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_962ba563711291db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_962ba563711291db)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_962ba563711291db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_962ba563711291db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_962ba563711291db)]
    #[bench::zero_run(args = (7usize), setup = setup_native_962ba563711291db)]
    #[bench::space_run(args = (8usize), setup = setup_native_962ba563711291db)]
    #[bench::newline_run(args = (9usize), setup = setup_native_962ba563711291db)]
    #[bench::alternating(args = (10usize), setup = setup_native_962ba563711291db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_962ba563711291db)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_962ba563711291db)]
    fn native_962ba563711291db(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_962ba563711291db"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_962ba563711291db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_962BA563711291DB,
        GROUP_NAME,
        "count_rust_i_java_openjdk_version_962ba563711291db"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_962ba563711291db)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_962ba563711291db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_962ba563711291db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_962ba563711291db)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_962ba563711291db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_962ba563711291db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_962ba563711291db)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_962ba563711291db)]
    #[bench::space_run(args = (8usize), setup = setup_rust_962ba563711291db)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_962ba563711291db)]
    #[bench::alternating(args = (10usize), setup = setup_rust_962ba563711291db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_962ba563711291db)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_962ba563711291db)]
    fn rust_962ba563711291db(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_962ba563711291db"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_962ba563711291db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_962BA563711291DB,
        GROUP_NAME,
        "count_rust_i_java_openjdk_version_962ba563711291db"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_962ba563711291db)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_962ba563711291db)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_962ba563711291db)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_962ba563711291db)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_962ba563711291db)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_962ba563711291db)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_962ba563711291db)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_962ba563711291db)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_962ba563711291db)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_962ba563711291db)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_962ba563711291db)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_962ba563711291db)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_962ba563711291db)]
    fn reference_962ba563711291db(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_962ba563711291db"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fd69bf22a3754607(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FD69BF22A3754607,
        GROUP_NAME,
        "count_java_s_s_s_iff_fd69bf22a3754607"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fd69bf22a3754607)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fd69bf22a3754607)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fd69bf22a3754607)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fd69bf22a3754607)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fd69bf22a3754607)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fd69bf22a3754607)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fd69bf22a3754607)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fd69bf22a3754607)]
    #[bench::space_run(args = (8usize), setup = setup_native_fd69bf22a3754607)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fd69bf22a3754607)]
    #[bench::alternating(args = (10usize), setup = setup_native_fd69bf22a3754607)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fd69bf22a3754607)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fd69bf22a3754607)]
    fn native_fd69bf22a3754607(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fd69bf22a3754607"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd69bf22a3754607(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FD69BF22A3754607,
        GROUP_NAME,
        "count_rust_s_s_s_iff_fd69bf22a3754607"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fd69bf22a3754607)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd69bf22a3754607)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd69bf22a3754607)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd69bf22a3754607)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd69bf22a3754607)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd69bf22a3754607)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd69bf22a3754607)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd69bf22a3754607)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd69bf22a3754607)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd69bf22a3754607)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd69bf22a3754607)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd69bf22a3754607)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd69bf22a3754607)]
    fn rust_fd69bf22a3754607(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd69bf22a3754607"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd69bf22a3754607(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD69BF22A3754607,
        GROUP_NAME,
        "count_rust_s_s_s_iff_fd69bf22a3754607"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd69bf22a3754607)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd69bf22a3754607)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd69bf22a3754607)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd69bf22a3754607)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd69bf22a3754607)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd69bf22a3754607)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd69bf22a3754607)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd69bf22a3754607)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd69bf22a3754607)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd69bf22a3754607)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd69bf22a3754607)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd69bf22a3754607)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd69bf22a3754607)]
    fn reference_fd69bf22a3754607(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd69bf22a3754607"
        );
        std::hint::black_box(result)
    }
    fn setup_native_34e2d7ea889e31cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_34E2D7EA889E31CF,
        GROUP_NAME,
        "count_java_datanodevolume_undefineddata_34e2d7ea889e31cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_34e2d7ea889e31cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_34e2d7ea889e31cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_34e2d7ea889e31cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_34e2d7ea889e31cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_34e2d7ea889e31cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_34e2d7ea889e31cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_34e2d7ea889e31cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_34e2d7ea889e31cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_34e2d7ea889e31cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_34e2d7ea889e31cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_34e2d7ea889e31cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_34e2d7ea889e31cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_34e2d7ea889e31cf)]
    fn native_34e2d7ea889e31cf(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_34e2d7ea889e31cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34e2d7ea889e31cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34E2D7EA889E31CF,
        GROUP_NAME,
        "count_rust_datanodevolume_undefineddata_34e2d7ea889e31cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34e2d7ea889e31cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34e2d7ea889e31cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34e2d7ea889e31cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34e2d7ea889e31cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34e2d7ea889e31cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34e2d7ea889e31cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34e2d7ea889e31cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34e2d7ea889e31cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34e2d7ea889e31cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34e2d7ea889e31cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34e2d7ea889e31cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34e2d7ea889e31cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34e2d7ea889e31cf)]
    fn rust_34e2d7ea889e31cf(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34e2d7ea889e31cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34e2d7ea889e31cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34E2D7EA889E31CF,
        GROUP_NAME,
        "count_rust_datanodevolume_undefineddata_34e2d7ea889e31cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34e2d7ea889e31cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34e2d7ea889e31cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34e2d7ea889e31cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34e2d7ea889e31cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34e2d7ea889e31cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34e2d7ea889e31cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34e2d7ea889e31cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34e2d7ea889e31cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34e2d7ea889e31cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34e2d7ea889e31cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34e2d7ea889e31cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34e2d7ea889e31cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34e2d7ea889e31cf)]
    fn reference_34e2d7ea889e31cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34e2d7ea889e31cf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f0c29fc888df9448(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F0C29FC888DF9448,
        GROUP_NAME,
        "count_java_classes_lib_f0c29fc888df9448"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f0c29fc888df9448)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f0c29fc888df9448)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f0c29fc888df9448)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f0c29fc888df9448)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f0c29fc888df9448)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f0c29fc888df9448)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f0c29fc888df9448)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f0c29fc888df9448)]
    #[bench::space_run(args = (8usize), setup = setup_native_f0c29fc888df9448)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f0c29fc888df9448)]
    #[bench::alternating(args = (10usize), setup = setup_native_f0c29fc888df9448)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f0c29fc888df9448)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f0c29fc888df9448)]
    fn native_f0c29fc888df9448(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f0c29fc888df9448"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f0c29fc888df9448(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F0C29FC888DF9448,
        GROUP_NAME,
        "count_rust_classes_lib_f0c29fc888df9448"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f0c29fc888df9448)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f0c29fc888df9448)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f0c29fc888df9448)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f0c29fc888df9448)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f0c29fc888df9448)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f0c29fc888df9448)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f0c29fc888df9448)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f0c29fc888df9448)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f0c29fc888df9448)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f0c29fc888df9448)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f0c29fc888df9448)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f0c29fc888df9448)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f0c29fc888df9448)]
    fn rust_f0c29fc888df9448(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f0c29fc888df9448"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f0c29fc888df9448(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F0C29FC888DF9448,
        GROUP_NAME,
        "count_rust_classes_lib_f0c29fc888df9448"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f0c29fc888df9448)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f0c29fc888df9448)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f0c29fc888df9448)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f0c29fc888df9448)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f0c29fc888df9448)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f0c29fc888df9448)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f0c29fc888df9448)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f0c29fc888df9448)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f0c29fc888df9448)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f0c29fc888df9448)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f0c29fc888df9448)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f0c29fc888df9448)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f0c29fc888df9448)]
    fn reference_f0c29fc888df9448(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f0c29fc888df9448"
        );
        std::hint::black_box(result)
    }
    fn setup_native_03be8592e19dd837(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_03BE8592E19DD837,
        GROUP_NAME,
        "count_java_s_s_s_s_03be8592e19dd837"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_03be8592e19dd837)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_03be8592e19dd837)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_03be8592e19dd837)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_03be8592e19dd837)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_03be8592e19dd837)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_03be8592e19dd837)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_03be8592e19dd837)]
    #[bench::zero_run(args = (7usize), setup = setup_native_03be8592e19dd837)]
    #[bench::space_run(args = (8usize), setup = setup_native_03be8592e19dd837)]
    #[bench::newline_run(args = (9usize), setup = setup_native_03be8592e19dd837)]
    #[bench::alternating(args = (10usize), setup = setup_native_03be8592e19dd837)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_03be8592e19dd837)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_03be8592e19dd837)]
    fn native_03be8592e19dd837(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_03be8592e19dd837"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_03be8592e19dd837(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_03BE8592E19DD837,
        GROUP_NAME,
        "count_rust_s_s_s_s_03be8592e19dd837"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_03be8592e19dd837)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_03be8592e19dd837)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_03be8592e19dd837)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_03be8592e19dd837)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_03be8592e19dd837)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_03be8592e19dd837)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_03be8592e19dd837)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_03be8592e19dd837)]
    #[bench::space_run(args = (8usize), setup = setup_rust_03be8592e19dd837)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_03be8592e19dd837)]
    #[bench::alternating(args = (10usize), setup = setup_rust_03be8592e19dd837)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_03be8592e19dd837)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_03be8592e19dd837)]
    fn rust_03be8592e19dd837(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_03be8592e19dd837"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_03be8592e19dd837(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_03BE8592E19DD837,
        GROUP_NAME,
        "count_rust_s_s_s_s_03be8592e19dd837"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_03be8592e19dd837)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_03be8592e19dd837)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_03be8592e19dd837)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_03be8592e19dd837)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_03be8592e19dd837)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_03be8592e19dd837)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_03be8592e19dd837)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_03be8592e19dd837)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_03be8592e19dd837)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_03be8592e19dd837)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_03be8592e19dd837)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_03be8592e19dd837)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_03be8592e19dd837)]
    fn reference_03be8592e19dd837(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_03be8592e19dd837"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2379b5d6bf955461(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2379B5D6BF955461,
        GROUP_NAME,
        "count_java_woodstox_core_stax2_api_2379b5d6bf955461"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2379b5d6bf955461)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2379b5d6bf955461)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2379b5d6bf955461)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2379b5d6bf955461)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2379b5d6bf955461)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2379b5d6bf955461)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2379b5d6bf955461)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2379b5d6bf955461)]
    #[bench::space_run(args = (8usize), setup = setup_native_2379b5d6bf955461)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2379b5d6bf955461)]
    #[bench::alternating(args = (10usize), setup = setup_native_2379b5d6bf955461)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2379b5d6bf955461)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2379b5d6bf955461)]
    fn native_2379b5d6bf955461(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2379b5d6bf955461"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2379b5d6bf955461(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2379B5D6BF955461,
        GROUP_NAME,
        "count_rust_woodstox_core_stax2_api_2379b5d6bf955461"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2379b5d6bf955461)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2379b5d6bf955461)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2379b5d6bf955461)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2379b5d6bf955461)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2379b5d6bf955461)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2379b5d6bf955461)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2379b5d6bf955461)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2379b5d6bf955461)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2379b5d6bf955461)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2379b5d6bf955461)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2379b5d6bf955461)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2379b5d6bf955461)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2379b5d6bf955461)]
    fn rust_2379b5d6bf955461(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2379b5d6bf955461"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2379b5d6bf955461(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2379B5D6BF955461,
        GROUP_NAME,
        "count_rust_woodstox_core_stax2_api_2379b5d6bf955461"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2379b5d6bf955461)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2379b5d6bf955461)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2379b5d6bf955461)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2379b5d6bf955461)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2379b5d6bf955461)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2379b5d6bf955461)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2379b5d6bf955461)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2379b5d6bf955461)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2379b5d6bf955461)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2379b5d6bf955461)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2379b5d6bf955461)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2379b5d6bf955461)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2379b5d6bf955461)]
    fn reference_2379b5d6bf955461(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2379b5d6bf955461"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed6b1072bbc4253c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_ED6B1072BBC4253C, GROUP_NAME, "count_rust_n_ed6b1072bbc4253c")]
    #[bench::empty(args = (0usize), setup = setup_rust_ed6b1072bbc4253c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed6b1072bbc4253c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed6b1072bbc4253c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed6b1072bbc4253c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed6b1072bbc4253c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed6b1072bbc4253c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed6b1072bbc4253c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed6b1072bbc4253c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed6b1072bbc4253c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed6b1072bbc4253c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed6b1072bbc4253c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed6b1072bbc4253c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed6b1072bbc4253c)]
    fn rust_ed6b1072bbc4253c(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed6b1072bbc4253c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed6b1072bbc4253c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED6B1072BBC4253C,
        GROUP_NAME,
        "count_rust_n_ed6b1072bbc4253c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed6b1072bbc4253c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed6b1072bbc4253c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed6b1072bbc4253c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed6b1072bbc4253c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed6b1072bbc4253c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed6b1072bbc4253c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed6b1072bbc4253c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed6b1072bbc4253c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed6b1072bbc4253c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed6b1072bbc4253c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed6b1072bbc4253c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed6b1072bbc4253c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed6b1072bbc4253c)]
    fn reference_ed6b1072bbc4253c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed6b1072bbc4253c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4abbf8ebd23b1271(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4ABBF8EBD23B1271,
        GROUP_NAME,
        "count_java_pattern_4abbf8ebd23b1271"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4abbf8ebd23b1271)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4abbf8ebd23b1271)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4abbf8ebd23b1271)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4abbf8ebd23b1271)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4abbf8ebd23b1271)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4abbf8ebd23b1271)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4abbf8ebd23b1271)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4abbf8ebd23b1271)]
    #[bench::space_run(args = (8usize), setup = setup_native_4abbf8ebd23b1271)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4abbf8ebd23b1271)]
    #[bench::alternating(args = (10usize), setup = setup_native_4abbf8ebd23b1271)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4abbf8ebd23b1271)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4abbf8ebd23b1271)]
    fn native_4abbf8ebd23b1271(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4abbf8ebd23b1271"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4abbf8ebd23b1271(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4ABBF8EBD23B1271,
        GROUP_NAME,
        "count_rust_pattern_4abbf8ebd23b1271"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4abbf8ebd23b1271)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4abbf8ebd23b1271)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4abbf8ebd23b1271)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4abbf8ebd23b1271)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4abbf8ebd23b1271)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4abbf8ebd23b1271)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4abbf8ebd23b1271)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4abbf8ebd23b1271)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4abbf8ebd23b1271)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4abbf8ebd23b1271)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4abbf8ebd23b1271)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4abbf8ebd23b1271)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4abbf8ebd23b1271)]
    fn rust_4abbf8ebd23b1271(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4abbf8ebd23b1271"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4abbf8ebd23b1271(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4ABBF8EBD23B1271,
        GROUP_NAME,
        "count_rust_pattern_4abbf8ebd23b1271"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4abbf8ebd23b1271)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4abbf8ebd23b1271)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4abbf8ebd23b1271)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4abbf8ebd23b1271)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4abbf8ebd23b1271)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4abbf8ebd23b1271)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4abbf8ebd23b1271)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4abbf8ebd23b1271)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4abbf8ebd23b1271)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4abbf8ebd23b1271)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4abbf8ebd23b1271)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4abbf8ebd23b1271)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4abbf8ebd23b1271)]
    fn reference_4abbf8ebd23b1271(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4abbf8ebd23b1271"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6f90664533e62313(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6F90664533E62313,
        GROUP_NAME,
        "count_java_n_l_d_t_6f90664533e62313"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6f90664533e62313)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6f90664533e62313)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6f90664533e62313)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6f90664533e62313)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6f90664533e62313)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6f90664533e62313)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6f90664533e62313)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6f90664533e62313)]
    #[bench::space_run(args = (8usize), setup = setup_native_6f90664533e62313)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6f90664533e62313)]
    #[bench::alternating(args = (10usize), setup = setup_native_6f90664533e62313)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6f90664533e62313)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6f90664533e62313)]
    fn native_6f90664533e62313(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6f90664533e62313"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f90664533e62313(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6F90664533E62313,
        GROUP_NAME,
        "count_rust_n_l_d_t_6f90664533e62313"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6f90664533e62313)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f90664533e62313)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f90664533e62313)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f90664533e62313)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f90664533e62313)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f90664533e62313)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f90664533e62313)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f90664533e62313)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f90664533e62313)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f90664533e62313)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f90664533e62313)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f90664533e62313)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f90664533e62313)]
    fn rust_6f90664533e62313(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f90664533e62313"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f90664533e62313(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F90664533E62313,
        GROUP_NAME,
        "count_rust_n_l_d_t_6f90664533e62313"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f90664533e62313)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f90664533e62313)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f90664533e62313)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f90664533e62313)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f90664533e62313)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f90664533e62313)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f90664533e62313)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f90664533e62313)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f90664533e62313)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f90664533e62313)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f90664533e62313)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f90664533e62313)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f90664533e62313)]
    fn reference_6f90664533e62313(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f90664533e62313"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec9cc1c286e91c4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC9CC1C286E91C4A,
        GROUP_NAME,
        "count_rust_i_center_left_right_ec9cc1c286e91c4a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec9cc1c286e91c4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec9cc1c286e91c4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec9cc1c286e91c4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec9cc1c286e91c4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec9cc1c286e91c4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec9cc1c286e91c4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec9cc1c286e91c4a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec9cc1c286e91c4a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec9cc1c286e91c4a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec9cc1c286e91c4a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec9cc1c286e91c4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec9cc1c286e91c4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec9cc1c286e91c4a)]
    fn rust_ec9cc1c286e91c4a(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec9cc1c286e91c4a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec9cc1c286e91c4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC9CC1C286E91C4A,
        GROUP_NAME,
        "count_rust_i_center_left_right_ec9cc1c286e91c4a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec9cc1c286e91c4a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec9cc1c286e91c4a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec9cc1c286e91c4a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec9cc1c286e91c4a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec9cc1c286e91c4a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec9cc1c286e91c4a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec9cc1c286e91c4a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec9cc1c286e91c4a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec9cc1c286e91c4a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec9cc1c286e91c4a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec9cc1c286e91c4a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec9cc1c286e91c4a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec9cc1c286e91c4a)]
    fn reference_ec9cc1c286e91c4a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec9cc1c286e91c4a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e667bac96dee1c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7E667BAC96DEE1C6,
        GROUP_NAME,
        "count_rust_i_baseline_bottom_middle_7e667bac96dee1c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7e667bac96dee1c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e667bac96dee1c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e667bac96dee1c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e667bac96dee1c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e667bac96dee1c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e667bac96dee1c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e667bac96dee1c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e667bac96dee1c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e667bac96dee1c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e667bac96dee1c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e667bac96dee1c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e667bac96dee1c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e667bac96dee1c6)]
    fn rust_7e667bac96dee1c6(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e667bac96dee1c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e667bac96dee1c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E667BAC96DEE1C6,
        GROUP_NAME,
        "count_rust_i_baseline_bottom_middle_7e667bac96dee1c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e667bac96dee1c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e667bac96dee1c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e667bac96dee1c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e667bac96dee1c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e667bac96dee1c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e667bac96dee1c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e667bac96dee1c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e667bac96dee1c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e667bac96dee1c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e667bac96dee1c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e667bac96dee1c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e667bac96dee1c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e667bac96dee1c6)]
    fn reference_7e667bac96dee1c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e667bac96dee1c6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3c99ff3c8ed75443(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_3C99FF3C8ED75443, GROUP_NAME, "count_java_s_3c99ff3c8ed75443")]
    #[bench::empty(args = (0usize), setup = setup_native_3c99ff3c8ed75443)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3c99ff3c8ed75443)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3c99ff3c8ed75443)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3c99ff3c8ed75443)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3c99ff3c8ed75443)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3c99ff3c8ed75443)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3c99ff3c8ed75443)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3c99ff3c8ed75443)]
    #[bench::space_run(args = (8usize), setup = setup_native_3c99ff3c8ed75443)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3c99ff3c8ed75443)]
    #[bench::alternating(args = (10usize), setup = setup_native_3c99ff3c8ed75443)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3c99ff3c8ed75443)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3c99ff3c8ed75443)]
    fn native_3c99ff3c8ed75443(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3c99ff3c8ed75443"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3c99ff3c8ed75443(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3C99FF3C8ED75443, GROUP_NAME, "count_rust_s_3c99ff3c8ed75443")]
    #[bench::empty(args = (0usize), setup = setup_rust_3c99ff3c8ed75443)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3c99ff3c8ed75443)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3c99ff3c8ed75443)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3c99ff3c8ed75443)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3c99ff3c8ed75443)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3c99ff3c8ed75443)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3c99ff3c8ed75443)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3c99ff3c8ed75443)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3c99ff3c8ed75443)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3c99ff3c8ed75443)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3c99ff3c8ed75443)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3c99ff3c8ed75443)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3c99ff3c8ed75443)]
    fn rust_3c99ff3c8ed75443(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3c99ff3c8ed75443"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3c99ff3c8ed75443(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3C99FF3C8ED75443,
        GROUP_NAME,
        "count_rust_s_3c99ff3c8ed75443"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3c99ff3c8ed75443)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3c99ff3c8ed75443)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3c99ff3c8ed75443)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3c99ff3c8ed75443)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3c99ff3c8ed75443)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3c99ff3c8ed75443)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3c99ff3c8ed75443)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3c99ff3c8ed75443)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3c99ff3c8ed75443)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3c99ff3c8ed75443)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3c99ff3c8ed75443)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3c99ff3c8ed75443)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3c99ff3c8ed75443)]
    fn reference_3c99ff3c8ed75443(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3c99ff3c8ed75443"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a59a7d423fb929c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A59A7D423FB929C2,
        GROUP_NAME,
        "count_java_p_l_p_n_a59a7d423fb929c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a59a7d423fb929c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a59a7d423fb929c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a59a7d423fb929c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a59a7d423fb929c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a59a7d423fb929c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a59a7d423fb929c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a59a7d423fb929c2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a59a7d423fb929c2)]
    #[bench::space_run(args = (8usize), setup = setup_native_a59a7d423fb929c2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a59a7d423fb929c2)]
    #[bench::alternating(args = (10usize), setup = setup_native_a59a7d423fb929c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a59a7d423fb929c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a59a7d423fb929c2)]
    fn native_a59a7d423fb929c2(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a59a7d423fb929c2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a59a7d423fb929c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A59A7D423FB929C2,
        GROUP_NAME,
        "count_rust_p_l_p_n_a59a7d423fb929c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a59a7d423fb929c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a59a7d423fb929c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a59a7d423fb929c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a59a7d423fb929c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a59a7d423fb929c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a59a7d423fb929c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a59a7d423fb929c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a59a7d423fb929c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a59a7d423fb929c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a59a7d423fb929c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a59a7d423fb929c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a59a7d423fb929c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a59a7d423fb929c2)]
    fn rust_a59a7d423fb929c2(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a59a7d423fb929c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a59a7d423fb929c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A59A7D423FB929C2,
        GROUP_NAME,
        "count_rust_p_l_p_n_a59a7d423fb929c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a59a7d423fb929c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a59a7d423fb929c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a59a7d423fb929c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a59a7d423fb929c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a59a7d423fb929c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a59a7d423fb929c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a59a7d423fb929c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a59a7d423fb929c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a59a7d423fb929c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a59a7d423fb929c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a59a7d423fb929c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a59a7d423fb929c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a59a7d423fb929c2)]
    fn reference_a59a7d423fb929c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a59a7d423fb929c2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5378f6a6a073561f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_5378F6A6A073561F, GROUP_NAME, "count_java_s_5378f6a6a073561f")]
    #[bench::empty(args = (0usize), setup = setup_native_5378f6a6a073561f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5378f6a6a073561f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5378f6a6a073561f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5378f6a6a073561f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5378f6a6a073561f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5378f6a6a073561f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5378f6a6a073561f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5378f6a6a073561f)]
    #[bench::space_run(args = (8usize), setup = setup_native_5378f6a6a073561f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5378f6a6a073561f)]
    #[bench::alternating(args = (10usize), setup = setup_native_5378f6a6a073561f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5378f6a6a073561f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5378f6a6a073561f)]
    fn native_5378f6a6a073561f(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5378f6a6a073561f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5378f6a6a073561f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5378F6A6A073561F, GROUP_NAME, "count_rust_s_5378f6a6a073561f")]
    #[bench::empty(args = (0usize), setup = setup_rust_5378f6a6a073561f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5378f6a6a073561f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5378f6a6a073561f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5378f6a6a073561f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5378f6a6a073561f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5378f6a6a073561f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5378f6a6a073561f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5378f6a6a073561f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5378f6a6a073561f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5378f6a6a073561f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5378f6a6a073561f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5378f6a6a073561f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5378f6a6a073561f)]
    fn rust_5378f6a6a073561f(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5378f6a6a073561f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5378f6a6a073561f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5378F6A6A073561F,
        GROUP_NAME,
        "count_rust_s_5378f6a6a073561f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5378f6a6a073561f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5378f6a6a073561f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5378f6a6a073561f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5378f6a6a073561f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5378f6a6a073561f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5378f6a6a073561f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5378f6a6a073561f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5378f6a6a073561f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5378f6a6a073561f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5378f6a6a073561f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5378f6a6a073561f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5378f6a6a073561f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5378f6a6a073561f)]
    fn reference_5378f6a6a073561f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5378f6a6a073561f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b62dc4bcd9ff4677(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_B62DC4BCD9FF4677, GROUP_NAME, "count_java_d_d_b62dc4bcd9ff4677")]
    #[bench::empty(args = (0usize), setup = setup_native_b62dc4bcd9ff4677)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b62dc4bcd9ff4677)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b62dc4bcd9ff4677)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b62dc4bcd9ff4677)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b62dc4bcd9ff4677)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b62dc4bcd9ff4677)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b62dc4bcd9ff4677)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b62dc4bcd9ff4677)]
    #[bench::space_run(args = (8usize), setup = setup_native_b62dc4bcd9ff4677)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b62dc4bcd9ff4677)]
    #[bench::alternating(args = (10usize), setup = setup_native_b62dc4bcd9ff4677)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b62dc4bcd9ff4677)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b62dc4bcd9ff4677)]
    fn native_b62dc4bcd9ff4677(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b62dc4bcd9ff4677"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b62dc4bcd9ff4677(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B62DC4BCD9FF4677, GROUP_NAME, "count_rust_d_d_b62dc4bcd9ff4677")]
    #[bench::empty(args = (0usize), setup = setup_rust_b62dc4bcd9ff4677)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b62dc4bcd9ff4677)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b62dc4bcd9ff4677)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b62dc4bcd9ff4677)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b62dc4bcd9ff4677)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b62dc4bcd9ff4677)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b62dc4bcd9ff4677)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b62dc4bcd9ff4677)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b62dc4bcd9ff4677)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b62dc4bcd9ff4677)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b62dc4bcd9ff4677)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b62dc4bcd9ff4677)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b62dc4bcd9ff4677)]
    fn rust_b62dc4bcd9ff4677(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b62dc4bcd9ff4677"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b62dc4bcd9ff4677(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B62DC4BCD9FF4677,
        GROUP_NAME,
        "count_rust_d_d_b62dc4bcd9ff4677"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b62dc4bcd9ff4677)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b62dc4bcd9ff4677)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b62dc4bcd9ff4677)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b62dc4bcd9ff4677)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b62dc4bcd9ff4677)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b62dc4bcd9ff4677)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b62dc4bcd9ff4677)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b62dc4bcd9ff4677)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b62dc4bcd9ff4677)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b62dc4bcd9ff4677)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b62dc4bcd9ff4677)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b62dc4bcd9ff4677)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b62dc4bcd9ff4677)]
    fn reference_b62dc4bcd9ff4677(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b62dc4bcd9ff4677"
        );
        std::hint::black_box(result)
    }
    fn setup_native_08ac68f345f571ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_08AC68F345F571EC,
        GROUP_NAME,
        "count_java_sun_java_lang_util_08ac68f345f571ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_08ac68f345f571ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_08ac68f345f571ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_08ac68f345f571ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_08ac68f345f571ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_08ac68f345f571ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_08ac68f345f571ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_08ac68f345f571ec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_08ac68f345f571ec)]
    #[bench::space_run(args = (8usize), setup = setup_native_08ac68f345f571ec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_08ac68f345f571ec)]
    #[bench::alternating(args = (10usize), setup = setup_native_08ac68f345f571ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_08ac68f345f571ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_08ac68f345f571ec)]
    fn native_08ac68f345f571ec(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_08ac68f345f571ec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08ac68f345f571ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08AC68F345F571EC,
        GROUP_NAME,
        "count_rust_sun_java_lang_util_08ac68f345f571ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08ac68f345f571ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08ac68f345f571ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08ac68f345f571ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08ac68f345f571ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08ac68f345f571ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08ac68f345f571ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08ac68f345f571ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08ac68f345f571ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08ac68f345f571ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08ac68f345f571ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08ac68f345f571ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08ac68f345f571ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08ac68f345f571ec)]
    fn rust_08ac68f345f571ec(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08ac68f345f571ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08ac68f345f571ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08AC68F345F571EC,
        GROUP_NAME,
        "count_rust_sun_java_lang_util_08ac68f345f571ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08ac68f345f571ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08ac68f345f571ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08ac68f345f571ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08ac68f345f571ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08ac68f345f571ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08ac68f345f571ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08ac68f345f571ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08ac68f345f571ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08ac68f345f571ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08ac68f345f571ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08ac68f345f571ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08ac68f345f571ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08ac68f345f571ec)]
    fn reference_08ac68f345f571ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08ac68f345f571ec"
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
                criterion::BenchmarkId::new(NATIVE_D12964455B32A896.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d12964455b32a896(regime);
                    bencher.iter(|| native_d12964455b32a896(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D12964455B32A896.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d12964455b32a896(regime);
                    bencher.iter(|| rust_d12964455b32a896(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D12964455B32A896.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d12964455b32a896(regime);
                    bencher.iter(|| reference_d12964455b32a896(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_25795C71FE2046AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_25795c71fe2046aa(regime);
                    bencher.iter(|| native_25795c71fe2046aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_25795C71FE2046AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_25795c71fe2046aa(regime);
                    bencher.iter(|| rust_25795c71fe2046aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_25795C71FE2046AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_25795c71fe2046aa(regime);
                    bencher.iter(|| reference_25795c71fe2046aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_742007E81F098916.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_742007e81f098916(regime);
                    bencher.iter(|| native_742007e81f098916(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_742007E81F098916.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_742007e81f098916(regime);
                    bencher.iter(|| rust_742007e81f098916(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_742007E81F098916.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_742007e81f098916(regime);
                    bencher.iter(|| reference_742007e81f098916(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A630B8A5BEA0F20E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a630b8a5bea0f20e(regime);
                    bencher.iter(|| native_a630b8a5bea0f20e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A630B8A5BEA0F20E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a630b8a5bea0f20e(regime);
                    bencher.iter(|| rust_a630b8a5bea0f20e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A630B8A5BEA0F20E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a630b8a5bea0f20e(regime);
                    bencher.iter(|| reference_a630b8a5bea0f20e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_962BA563711291DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_962ba563711291db(regime);
                    bencher.iter(|| native_962ba563711291db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_962BA563711291DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_962ba563711291db(regime);
                    bencher.iter(|| rust_962ba563711291db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_962BA563711291DB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_962ba563711291db(regime);
                    bencher.iter(|| reference_962ba563711291db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FD69BF22A3754607.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fd69bf22a3754607(regime);
                    bencher.iter(|| native_fd69bf22a3754607(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD69BF22A3754607.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd69bf22a3754607(regime);
                    bencher.iter(|| rust_fd69bf22a3754607(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD69BF22A3754607.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd69bf22a3754607(regime);
                    bencher.iter(|| reference_fd69bf22a3754607(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_34E2D7EA889E31CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_34e2d7ea889e31cf(regime);
                    bencher.iter(|| native_34e2d7ea889e31cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34E2D7EA889E31CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34e2d7ea889e31cf(regime);
                    bencher.iter(|| rust_34e2d7ea889e31cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34E2D7EA889E31CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34e2d7ea889e31cf(regime);
                    bencher.iter(|| reference_34e2d7ea889e31cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F0C29FC888DF9448.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f0c29fc888df9448(regime);
                    bencher.iter(|| native_f0c29fc888df9448(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F0C29FC888DF9448.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f0c29fc888df9448(regime);
                    bencher.iter(|| rust_f0c29fc888df9448(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F0C29FC888DF9448.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f0c29fc888df9448(regime);
                    bencher.iter(|| reference_f0c29fc888df9448(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_03BE8592E19DD837.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_03be8592e19dd837(regime);
                    bencher.iter(|| native_03be8592e19dd837(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_03BE8592E19DD837.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_03be8592e19dd837(regime);
                    bencher.iter(|| rust_03be8592e19dd837(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_03BE8592E19DD837.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_03be8592e19dd837(regime);
                    bencher.iter(|| reference_03be8592e19dd837(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2379B5D6BF955461.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2379b5d6bf955461(regime);
                    bencher.iter(|| native_2379b5d6bf955461(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2379B5D6BF955461.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2379b5d6bf955461(regime);
                    bencher.iter(|| rust_2379b5d6bf955461(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2379B5D6BF955461.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2379b5d6bf955461(regime);
                    bencher.iter(|| reference_2379b5d6bf955461(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED6B1072BBC4253C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed6b1072bbc4253c(regime);
                    bencher.iter(|| rust_ed6b1072bbc4253c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED6B1072BBC4253C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed6b1072bbc4253c(regime);
                    bencher.iter(|| reference_ed6b1072bbc4253c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4ABBF8EBD23B1271.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4abbf8ebd23b1271(regime);
                    bencher.iter(|| native_4abbf8ebd23b1271(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4ABBF8EBD23B1271.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4abbf8ebd23b1271(regime);
                    bencher.iter(|| rust_4abbf8ebd23b1271(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4ABBF8EBD23B1271.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4abbf8ebd23b1271(regime);
                    bencher.iter(|| reference_4abbf8ebd23b1271(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6F90664533E62313.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6f90664533e62313(regime);
                    bencher.iter(|| native_6f90664533e62313(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F90664533E62313.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f90664533e62313(regime);
                    bencher.iter(|| rust_6f90664533e62313(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F90664533E62313.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f90664533e62313(regime);
                    bencher.iter(|| reference_6f90664533e62313(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC9CC1C286E91C4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec9cc1c286e91c4a(regime);
                    bencher.iter(|| rust_ec9cc1c286e91c4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC9CC1C286E91C4A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec9cc1c286e91c4a(regime);
                    bencher.iter(|| reference_ec9cc1c286e91c4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E667BAC96DEE1C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e667bac96dee1c6(regime);
                    bencher.iter(|| rust_7e667bac96dee1c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E667BAC96DEE1C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e667bac96dee1c6(regime);
                    bencher.iter(|| reference_7e667bac96dee1c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3C99FF3C8ED75443.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3c99ff3c8ed75443(regime);
                    bencher.iter(|| native_3c99ff3c8ed75443(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3C99FF3C8ED75443.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3c99ff3c8ed75443(regime);
                    bencher.iter(|| rust_3c99ff3c8ed75443(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3C99FF3C8ED75443.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3c99ff3c8ed75443(regime);
                    bencher.iter(|| reference_3c99ff3c8ed75443(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A59A7D423FB929C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a59a7d423fb929c2(regime);
                    bencher.iter(|| native_a59a7d423fb929c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A59A7D423FB929C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a59a7d423fb929c2(regime);
                    bencher.iter(|| rust_a59a7d423fb929c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A59A7D423FB929C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a59a7d423fb929c2(regime);
                    bencher.iter(|| reference_a59a7d423fb929c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5378F6A6A073561F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5378f6a6a073561f(regime);
                    bencher.iter(|| native_5378f6a6a073561f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5378F6A6A073561F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5378f6a6a073561f(regime);
                    bencher.iter(|| rust_5378f6a6a073561f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5378F6A6A073561F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5378f6a6a073561f(regime);
                    bencher.iter(|| reference_5378f6a6a073561f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B62DC4BCD9FF4677.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b62dc4bcd9ff4677(regime);
                    bencher.iter(|| native_b62dc4bcd9ff4677(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B62DC4BCD9FF4677.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b62dc4bcd9ff4677(regime);
                    bencher.iter(|| rust_b62dc4bcd9ff4677(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B62DC4BCD9FF4677.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b62dc4bcd9ff4677(regime);
                    bencher.iter(|| reference_b62dc4bcd9ff4677(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_08AC68F345F571EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_08ac68f345f571ec(regime);
                    bencher.iter(|| native_08ac68f345f571ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08AC68F345F571EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08ac68f345f571ec(regime);
                    bencher.iter(|| rust_08ac68f345f571ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08AC68F345F571EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08ac68f345f571ec(regime);
                    bencher.iter(|| reference_08ac68f345f571ec(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_D12964455B32A896 , RUST_D12964455B32A896 , REFERENCE_D12964455B32A896 , NATIVE_25795C71FE2046AA , RUST_25795C71FE2046AA , REFERENCE_25795C71FE2046AA , NATIVE_742007E81F098916 , RUST_742007E81F098916 , REFERENCE_742007E81F098916 , NATIVE_A630B8A5BEA0F20E , RUST_A630B8A5BEA0F20E , REFERENCE_A630B8A5BEA0F20E , NATIVE_962BA563711291DB , RUST_962BA563711291DB , REFERENCE_962BA563711291DB , NATIVE_FD69BF22A3754607 , RUST_FD69BF22A3754607 , REFERENCE_FD69BF22A3754607 , NATIVE_34E2D7EA889E31CF , RUST_34E2D7EA889E31CF , REFERENCE_34E2D7EA889E31CF , NATIVE_F0C29FC888DF9448 , RUST_F0C29FC888DF9448 , REFERENCE_F0C29FC888DF9448 , NATIVE_03BE8592E19DD837 , RUST_03BE8592E19DD837 , REFERENCE_03BE8592E19DD837 , NATIVE_2379B5D6BF955461 , RUST_2379B5D6BF955461 , REFERENCE_2379B5D6BF955461 , RUST_ED6B1072BBC4253C , REFERENCE_ED6B1072BBC4253C , NATIVE_4ABBF8EBD23B1271 , RUST_4ABBF8EBD23B1271 , REFERENCE_4ABBF8EBD23B1271 , NATIVE_6F90664533E62313 , RUST_6F90664533E62313 , REFERENCE_6F90664533E62313 , RUST_EC9CC1C286E91C4A , REFERENCE_EC9CC1C286E91C4A , RUST_7E667BAC96DEE1C6 , REFERENCE_7E667BAC96DEE1C6 , NATIVE_3C99FF3C8ED75443 , RUST_3C99FF3C8ED75443 , REFERENCE_3C99FF3C8ED75443 , NATIVE_A59A7D423FB929C2 , RUST_A59A7D423FB929C2 , REFERENCE_A59A7D423FB929C2 , NATIVE_5378F6A6A073561F , RUST_5378F6A6A073561F , REFERENCE_5378F6A6A073561F , NATIVE_B62DC4BCD9FF4677 , RUST_B62DC4BCD9FF4677 , REFERENCE_B62DC4BCD9FF4677 , NATIVE_08AC68F345F571EC , RUST_08AC68F345F571EC , REFERENCE_08AC68F345F571EC] , } , } ,);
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
