//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_repeat_unicode_001";
regexity::regex!(Native0, "(.+) \\(v\\d+\\)", dialect = Java);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(.+) \\(v\\d+\\)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(.+) (?:State:)? (.+) CPU usage on sample: .+",
    dialect = Java
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(.+) (?:State:)? (.+) CPU usage on sample: .+",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "([0-9a-f]{32}) [ \\*](.+)", dialect = Java);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "([0-9a-f]{32}) [ \\*](.+)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "(\\d{1,2})[^\\d]*", dialect = Java);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "(\\d{1,2})[^\\d]*", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "(\\d{2,4})[^\\d]*", dialect = Java);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "(\\d{2,4})[^\\d]*", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(\\d{1,2}):(\\d{1,2}):(\\d{1,2})[^\\d]*",
    dialect = Java
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(\\d{1,2}):(\\d{1,2}):(\\d{1,2})[^\\d]*",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "([[a-f]|(0-9)]*)-([[a-f]|(0-9)]*)(\\s)*([rxwps\\-]*)",
    dialect = Java
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "([[a-f]|(0-9)]*)-([[a-f]|(0-9)]*)(\\s)*([rxwps\\-]*)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(\\s*)(\\d+)(\\s*)(bci:)(.+)", dialect = Java);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(\\s*)(\\d+)(\\s*)(bci:)(.+)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(.*)/([0-9]+[KMB]?)", dialect = Java);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(.*)/([0-9]+[KMB]?)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "(.*):([^:]+):([^:]+)", dialect = Java);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "(.*):([^:]+):([^:]+)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(.*)\\[([0-9]*)\\-([0-9]*)\\](.*)",
    dialect = Java
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(.*)\\[([0-9]*)\\-([0-9]*)\\](.*)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(?<name>.*)\\((?<args>.*)\\)(?<return>.*)",
    dialect = Java
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "(?<name>.*)\\((?<args>.*)\\)(?<return>.*)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(.*)\\((.*)\\)", dialect = Java);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(.*)\\((.*)\\)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(.*)/.*?/edu/umd.*", dialect = Java);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(.*)/.*?/edu/umd.*", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(?<username>.*)'s password:\\s?", dialect = Java);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(?<username>.*)'s password:\\s?", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(~?)([A-Z]+)\\((.+)\\)", dialect = Java);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(~?)([A-Z]+)\\((.+)\\)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(?is)doctype\\s+html\\s?.*", dialect = Java);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(?is)doctype\\s+html\\s?.*", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "(?i)CREATE\\s+TABLE\\s+\\S+\\s+AS\\s+SELECT",
    dialect = Java
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "(?i)CREATE\\s+TABLE\\s+\\S+\\s+AS\\s+SELECT",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "[a-zA-Z0-9_].*", dialect = Java);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "[a-zA-Z0-9_].*", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "[a-zA-Z_].*", dialect = Java);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "[a-zA-Z_].*", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "[A-Za-z]:[\\\\/].*", dialect = Java);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "[A-Za-z]:[\\\\/].*", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\s+.*", dialect = Java);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\s+.*", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\w+-snapshot-([a-z0-9]+)", dialect = Java);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\w+-snapshot-([a-z0-9]+)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "\\S+-taskmanager-([\\d]+)-([\\d]+)",
    dialect = Java
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\S+-taskmanager-([\\d]+)-([\\d]+)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\s+href=\"([^\"]*)\"", dialect = Java);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\s+href=\"([^\"]*)\"", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "[^:]+:", dialect = Java);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "[^:]+:", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\d+\\.name", dialect = Java);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\d+\\.name", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    ".+ compile_id='[0-9]+'.*( compile_id='[0-9]+)",
    dialect = Java
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    ".+ compile_id='[0-9]+'.*( compile_id='[0-9]+)",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, ".+\\$\\d+", dialect = Java);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, ".+\\$\\d+", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\d+_\\d+", dialect = Java);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\d+_\\d+", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "[^\\p{Cc}^\\s]+/[^\\p{Cc}^\\s]+", dialect = Java);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "[^\\p{Cc}^\\s]+/[^\\p{Cc}^\\s]+", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\d+x\\d+", dialect = Java);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\d+x\\d+", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 697usize,
        id: "6e3e3da24ee17e05",
        pattern: "(.+) \\(v\\d+\\)",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/rest/admin-v2/services/src/main/java/org/keycloak/admin/internal/openapi/JavaDocExampleGenerator.java",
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
        index: 696usize,
        id: "df0bf7627077450a",
        pattern: "(.+) (?:State:)? (.+) CPU usage on sample: .+",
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
        index: 2343usize,
        id: "1eaf4db23d68962b",
        pattern: "([0-9a-f]{32}) [ \\*](.+)",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-hdfs-project/hadoop-hdfs/src/main/java/org/apache/hadoop/hdfs/util/MD5FileUtils.java",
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
        index: 2781usize,
        id: "4d91c72453ffa6e9",
        pattern: "(\\d{1,2})[^\\d]*",
        engine: "Java Pattern",
        url: "https://github.com/square/okhttp/blob/b830f03c8f161883e0213c22c170c3d1f5f5eaa6/okhttp/src/commonJvmAndroid/kotlin/okhttp3/Cookie.kt",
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
        index: 2786usize,
        id: "e3088d3ba614bdf2",
        pattern: "(\\d{2,4})[^\\d]*",
        engine: "Java Pattern",
        url: "https://github.com/square/okhttp/blob/b830f03c8f161883e0213c22c170c3d1f5f5eaa6/okhttp/src/commonJvmAndroid/kotlin/okhttp3/Cookie.kt",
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
        index: 2780usize,
        id: "0b56507cf2695741",
        pattern: "(\\d{1,2}):(\\d{1,2}):(\\d{1,2})[^\\d]*",
        engine: "Java Pattern",
        url: "https://github.com/square/okhttp/blob/b830f03c8f161883e0213c22c170c3d1f5f5eaa6/okhttp/src/commonJvmAndroid/kotlin/okhttp3/Cookie.kt",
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
        index: 2389usize,
        id: "71289fc6cc27affe",
        pattern: "([[a-f]|(0-9)]*)-([[a-f]|(0-9)]*)(\\s)*([rxwps\\-]*)",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-yarn-project/hadoop-yarn/hadoop-yarn-common/src/main/java/org/apache/hadoop/yarn/util/ProcfsBasedProcessTree.java",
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
        index: 2827usize,
        id: "6573223472c62822",
        pattern: "(\\s*)(\\d+)(\\s*)(bci:)(.+)",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/utils/IdealGraphVisualizer/Data/src/main/java/com/sun/hotspot/igv/data/InputMethod.java",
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
        index: 646usize,
        id: "f34ec512dae42f78",
        pattern: "(.*)/([0-9]+[KMB]?)",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/tools/stress/src/org/apache/cassandra/stress/settings/OptionRatioDistribution.java",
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
        index: 649usize,
        id: "868405416325a996",
        pattern: "(.*):([^:]+):([^:]+)",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/git4idea/backend/src/attributes/GitCheckAttrParser.java",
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
        index: 659usize,
        id: "cf4da26ed96df95c",
        pattern: "(.*)\\[([0-9]*)\\-([0-9]*)\\](.*)",
        engine: "Java Pattern",
        url: "https://github.com/apache/kafka/blob/74e37d733b9515823c5100ce30ad1211f25a6b3f/trogdor/src/main/java/org/apache/kafka/trogdor/common/StringExpander.java",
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
        index: 1347usize,
        id: "ceb89095d4362182",
        pattern: "(?<name>.*)\\((?<args>.*)\\)(?<return>.*)",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.jdeps/share/classes/com/sun/tools/jdeprscan/Pretty.java",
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
        index: 657usize,
        id: "c264d14c45248efe",
        pattern: "(.*)\\((.*)\\)",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/junit_rt/src/com/intellij/junit4/JUnit4ReflectionUtil.java",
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
        index: 648usize,
        id: "4813f00c7adab92a",
        pattern: "(.*)/.*?/edu/umd.*",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/main/java/edu/umd/cs/findbugs/DetectorFactoryCollection.java",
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
        index: 1374usize,
        id: "4d66ea7bfd84f9a8",
        pattern: "(?<username>.*)'s password:\\s?",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/external-process-auth-helper/src/externalProcessAuthHelper/SshPrompts.java",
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
        index: 3258usize,
        id: "2e0127af2765b614",
        pattern: "(~?)([A-Z]+)\\((.+)\\)",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/tools/stress/src/org/apache/cassandra/stress/settings/OptionDistribution.java",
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
        index: 1634usize,
        id: "6a743c8253ec92fc",
        pattern: "(?is)doctype\\s+html\\s?.*",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/jdk/src/classes/build/tools/fixuppandoc/Main.java",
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
        index: 1481usize,
        id: "d57dea2271605f90",
        pattern: "(?i)CREATE\\s+TABLE\\s+\\S+\\s+AS\\s+SELECT",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/model/jpa/src/main/java/org/keycloak/connections/jpa/updater/liquibase/custom/CreateTableAsSelectGuard.java",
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
        index: 6169usize,
        id: "cf779abccd058200",
        pattern: "[a-zA-Z0-9_].*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/java/idea-ui/src/com/intellij/ide/starters/shared/ValidationFunctions.java",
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
        index: 6187usize,
        id: "f51965158e284156",
        pattern: "[a-zA-Z_].*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/java/idea-ui/src/com/intellij/ide/starters/shared/ValidationFunctions.java",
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
        index: 5594usize,
        id: "9a2cb42b07f0a63e",
        pattern: "[A-Za-z]:[\\\\/].*",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/FilePath.java",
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
        index: 8307usize,
        id: "ec6bef4b7c33a0dd",
        pattern: "\\s+.*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/threadDumpParser/src/com/intellij/threadDumpParser/ThreadDumpParser.java",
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
        index: 8388usize,
        id: "123bd6379ad9b443",
        pattern: "\\w+-snapshot-([a-z0-9]+)",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/build-tools-internal/src/main/java/org/elasticsearch/gradle/internal/RepositoriesSetupPlugin.java",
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
        index: 7298usize,
        id: "4d193dad86b6bfb0",
        pattern: "\\S+-taskmanager-([\\d]+)-([\\d]+)",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-kubernetes/src/main/java/org/apache/flink/kubernetes/KubernetesWorkerNode.java",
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
        index: 8326usize,
        id: "280b988e94ff180e",
        pattern: "\\s+href=\"([^\"]*)\"",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/theme/KeycloakSanitizerMethod.java",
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
        index: 5922usize,
        id: "ac4ecc04ea5b0b18",
        pattern: "[^:]+:",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.base/share/classes/java/text/CompactNumberFormat.java",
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
        index: 8035usize,
        id: "dfd1404d2b062b67",
        pattern: "\\d+\\.name",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-table/flink-table-common/src/main/java/org/apache/flink/table/descriptors/DescriptorProperties.java",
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
        index: 3526usize,
        id: "7358f56a408a8fae",
        pattern: ".+ compile_id='[0-9]+'.*( compile_id='[0-9]+)",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/utils/LogCompilation/src/main/java/com/sun/hotspot/tools/compiler/LogCleanupReader.java",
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
        index: 3543usize,
        id: "3da7ae932f453cbf",
        pattern: ".+\\$\\d+",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/main/java/edu/umd/cs/findbugs/detect/SerializableIdiom.java",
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
        index: 8038usize,
        id: "4112c14480d5684c",
        pattern: "\\d+_\\d+",
        engine: "Java Pattern",
        url: "https://github.com/apache/kafka/blob/74e37d733b9515823c5100ce30ad1211f25a6b3f/streams/src/main/java/org/apache/kafka/streams/processor/internals/StateDirectory.java",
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
        index: 5991usize,
        id: "4dee684fa66462b4",
        pattern: "[^\\p{Cc}^\\s]+/[^\\p{Cc}^\\s]+",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/lang-api/src/com/intellij/microservices/mime/MimeTypes.java",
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
        index: 8039usize,
        id: "8107f033825589d7",
        pattern: "\\d+x\\d+",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/Functions.java",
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
    fn setup_native_6e3e3da24ee17e05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_6E3E3DA24EE17E05, GROUP_NAME, "count_java_v_d_6e3e3da24ee17e05")]
    #[bench::empty(args = (0usize), setup = setup_native_6e3e3da24ee17e05)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6e3e3da24ee17e05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6e3e3da24ee17e05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6e3e3da24ee17e05)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6e3e3da24ee17e05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6e3e3da24ee17e05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6e3e3da24ee17e05)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6e3e3da24ee17e05)]
    #[bench::space_run(args = (8usize), setup = setup_native_6e3e3da24ee17e05)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6e3e3da24ee17e05)]
    #[bench::alternating(args = (10usize), setup = setup_native_6e3e3da24ee17e05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6e3e3da24ee17e05)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6e3e3da24ee17e05)]
    fn native_6e3e3da24ee17e05(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6e3e3da24ee17e05"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e3e3da24ee17e05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6E3E3DA24EE17E05, GROUP_NAME, "count_rust_v_d_6e3e3da24ee17e05")]
    #[bench::empty(args = (0usize), setup = setup_rust_6e3e3da24ee17e05)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e3e3da24ee17e05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e3e3da24ee17e05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e3e3da24ee17e05)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e3e3da24ee17e05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e3e3da24ee17e05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e3e3da24ee17e05)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e3e3da24ee17e05)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e3e3da24ee17e05)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e3e3da24ee17e05)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e3e3da24ee17e05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e3e3da24ee17e05)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e3e3da24ee17e05)]
    fn rust_6e3e3da24ee17e05(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e3e3da24ee17e05"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e3e3da24ee17e05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E3E3DA24EE17E05,
        GROUP_NAME,
        "count_rust_v_d_6e3e3da24ee17e05"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e3e3da24ee17e05)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e3e3da24ee17e05)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e3e3da24ee17e05)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e3e3da24ee17e05)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e3e3da24ee17e05)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e3e3da24ee17e05)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e3e3da24ee17e05)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e3e3da24ee17e05)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e3e3da24ee17e05)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e3e3da24ee17e05)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e3e3da24ee17e05)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e3e3da24ee17e05)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e3e3da24ee17e05)]
    fn reference_6e3e3da24ee17e05(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e3e3da24ee17e05"
        );
        std::hint::black_box(result)
    }
    fn setup_native_df0bf7627077450a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DF0BF7627077450A,
        GROUP_NAME,
        "count_java_state_cpu_usage_on_df0bf7627077450a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_df0bf7627077450a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_df0bf7627077450a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_df0bf7627077450a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_df0bf7627077450a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_df0bf7627077450a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_df0bf7627077450a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_df0bf7627077450a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_df0bf7627077450a)]
    #[bench::space_run(args = (8usize), setup = setup_native_df0bf7627077450a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_df0bf7627077450a)]
    #[bench::alternating(args = (10usize), setup = setup_native_df0bf7627077450a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_df0bf7627077450a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_df0bf7627077450a)]
    fn native_df0bf7627077450a(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_df0bf7627077450a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df0bf7627077450a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF0BF7627077450A,
        GROUP_NAME,
        "count_rust_state_cpu_usage_on_df0bf7627077450a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df0bf7627077450a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df0bf7627077450a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df0bf7627077450a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df0bf7627077450a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df0bf7627077450a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df0bf7627077450a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df0bf7627077450a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df0bf7627077450a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df0bf7627077450a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df0bf7627077450a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df0bf7627077450a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df0bf7627077450a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df0bf7627077450a)]
    fn rust_df0bf7627077450a(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df0bf7627077450a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df0bf7627077450a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF0BF7627077450A,
        GROUP_NAME,
        "count_rust_state_cpu_usage_on_df0bf7627077450a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df0bf7627077450a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df0bf7627077450a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df0bf7627077450a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df0bf7627077450a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df0bf7627077450a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df0bf7627077450a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df0bf7627077450a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df0bf7627077450a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df0bf7627077450a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df0bf7627077450a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df0bf7627077450a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df0bf7627077450a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df0bf7627077450a)]
    fn reference_df0bf7627077450a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df0bf7627077450a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1eaf4db23d68962b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1EAF4DB23D68962B,
        GROUP_NAME,
        "count_java_0_9a_f_32_1eaf4db23d68962b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1eaf4db23d68962b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1eaf4db23d68962b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1eaf4db23d68962b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1eaf4db23d68962b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1eaf4db23d68962b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1eaf4db23d68962b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1eaf4db23d68962b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1eaf4db23d68962b)]
    #[bench::space_run(args = (8usize), setup = setup_native_1eaf4db23d68962b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1eaf4db23d68962b)]
    #[bench::alternating(args = (10usize), setup = setup_native_1eaf4db23d68962b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1eaf4db23d68962b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1eaf4db23d68962b)]
    fn native_1eaf4db23d68962b(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1eaf4db23d68962b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1eaf4db23d68962b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1EAF4DB23D68962B,
        GROUP_NAME,
        "count_rust_0_9a_f_32_1eaf4db23d68962b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1eaf4db23d68962b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1eaf4db23d68962b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1eaf4db23d68962b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1eaf4db23d68962b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1eaf4db23d68962b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1eaf4db23d68962b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1eaf4db23d68962b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1eaf4db23d68962b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1eaf4db23d68962b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1eaf4db23d68962b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1eaf4db23d68962b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1eaf4db23d68962b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1eaf4db23d68962b)]
    fn rust_1eaf4db23d68962b(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1eaf4db23d68962b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1eaf4db23d68962b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1EAF4DB23D68962B,
        GROUP_NAME,
        "count_rust_0_9a_f_32_1eaf4db23d68962b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1eaf4db23d68962b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1eaf4db23d68962b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1eaf4db23d68962b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1eaf4db23d68962b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1eaf4db23d68962b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1eaf4db23d68962b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1eaf4db23d68962b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1eaf4db23d68962b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1eaf4db23d68962b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1eaf4db23d68962b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1eaf4db23d68962b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1eaf4db23d68962b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1eaf4db23d68962b)]
    fn reference_1eaf4db23d68962b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1eaf4db23d68962b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4d91c72453ffa6e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4D91C72453FFA6E9,
        GROUP_NAME,
        "count_java_d_1_2_d_4d91c72453ffa6e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4d91c72453ffa6e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4d91c72453ffa6e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4d91c72453ffa6e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4d91c72453ffa6e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4d91c72453ffa6e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4d91c72453ffa6e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4d91c72453ffa6e9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4d91c72453ffa6e9)]
    #[bench::space_run(args = (8usize), setup = setup_native_4d91c72453ffa6e9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4d91c72453ffa6e9)]
    #[bench::alternating(args = (10usize), setup = setup_native_4d91c72453ffa6e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4d91c72453ffa6e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4d91c72453ffa6e9)]
    fn native_4d91c72453ffa6e9(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4d91c72453ffa6e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4d91c72453ffa6e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4D91C72453FFA6E9,
        GROUP_NAME,
        "count_rust_d_1_2_d_4d91c72453ffa6e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4d91c72453ffa6e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4d91c72453ffa6e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4d91c72453ffa6e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4d91c72453ffa6e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4d91c72453ffa6e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4d91c72453ffa6e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4d91c72453ffa6e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4d91c72453ffa6e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4d91c72453ffa6e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4d91c72453ffa6e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4d91c72453ffa6e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4d91c72453ffa6e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4d91c72453ffa6e9)]
    fn rust_4d91c72453ffa6e9(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4d91c72453ffa6e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4d91c72453ffa6e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4D91C72453FFA6E9,
        GROUP_NAME,
        "count_rust_d_1_2_d_4d91c72453ffa6e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4d91c72453ffa6e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4d91c72453ffa6e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4d91c72453ffa6e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4d91c72453ffa6e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4d91c72453ffa6e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4d91c72453ffa6e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4d91c72453ffa6e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4d91c72453ffa6e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4d91c72453ffa6e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4d91c72453ffa6e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4d91c72453ffa6e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4d91c72453ffa6e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4d91c72453ffa6e9)]
    fn reference_4d91c72453ffa6e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4d91c72453ffa6e9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e3088d3ba614bdf2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E3088D3BA614BDF2,
        GROUP_NAME,
        "count_java_d_2_4_d_e3088d3ba614bdf2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e3088d3ba614bdf2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e3088d3ba614bdf2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e3088d3ba614bdf2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e3088d3ba614bdf2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e3088d3ba614bdf2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e3088d3ba614bdf2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e3088d3ba614bdf2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e3088d3ba614bdf2)]
    #[bench::space_run(args = (8usize), setup = setup_native_e3088d3ba614bdf2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e3088d3ba614bdf2)]
    #[bench::alternating(args = (10usize), setup = setup_native_e3088d3ba614bdf2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e3088d3ba614bdf2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e3088d3ba614bdf2)]
    fn native_e3088d3ba614bdf2(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e3088d3ba614bdf2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e3088d3ba614bdf2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E3088D3BA614BDF2,
        GROUP_NAME,
        "count_rust_d_2_4_d_e3088d3ba614bdf2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e3088d3ba614bdf2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3088d3ba614bdf2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3088d3ba614bdf2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3088d3ba614bdf2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3088d3ba614bdf2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3088d3ba614bdf2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3088d3ba614bdf2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3088d3ba614bdf2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3088d3ba614bdf2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3088d3ba614bdf2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3088d3ba614bdf2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3088d3ba614bdf2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3088d3ba614bdf2)]
    fn rust_e3088d3ba614bdf2(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3088d3ba614bdf2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3088d3ba614bdf2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3088D3BA614BDF2,
        GROUP_NAME,
        "count_rust_d_2_4_d_e3088d3ba614bdf2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3088d3ba614bdf2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3088d3ba614bdf2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3088d3ba614bdf2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3088d3ba614bdf2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3088d3ba614bdf2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3088d3ba614bdf2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3088d3ba614bdf2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3088d3ba614bdf2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3088d3ba614bdf2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3088d3ba614bdf2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3088d3ba614bdf2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3088d3ba614bdf2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3088d3ba614bdf2)]
    fn reference_e3088d3ba614bdf2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3088d3ba614bdf2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0b56507cf2695741(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0B56507CF2695741,
        GROUP_NAME,
        "count_java_d_1_2_d_0b56507cf2695741"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0b56507cf2695741)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0b56507cf2695741)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0b56507cf2695741)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0b56507cf2695741)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0b56507cf2695741)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0b56507cf2695741)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0b56507cf2695741)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0b56507cf2695741)]
    #[bench::space_run(args = (8usize), setup = setup_native_0b56507cf2695741)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0b56507cf2695741)]
    #[bench::alternating(args = (10usize), setup = setup_native_0b56507cf2695741)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0b56507cf2695741)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0b56507cf2695741)]
    fn native_0b56507cf2695741(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0b56507cf2695741"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0b56507cf2695741(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0B56507CF2695741,
        GROUP_NAME,
        "count_rust_d_1_2_d_0b56507cf2695741"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0b56507cf2695741)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0b56507cf2695741)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0b56507cf2695741)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0b56507cf2695741)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0b56507cf2695741)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0b56507cf2695741)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0b56507cf2695741)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0b56507cf2695741)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0b56507cf2695741)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0b56507cf2695741)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0b56507cf2695741)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0b56507cf2695741)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0b56507cf2695741)]
    fn rust_0b56507cf2695741(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0b56507cf2695741"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b56507cf2695741(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B56507CF2695741,
        GROUP_NAME,
        "count_rust_d_1_2_d_0b56507cf2695741"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b56507cf2695741)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b56507cf2695741)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b56507cf2695741)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b56507cf2695741)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b56507cf2695741)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b56507cf2695741)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b56507cf2695741)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b56507cf2695741)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b56507cf2695741)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b56507cf2695741)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b56507cf2695741)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b56507cf2695741)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b56507cf2695741)]
    fn reference_0b56507cf2695741(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b56507cf2695741"
        );
        std::hint::black_box(result)
    }
    fn setup_native_71289fc6cc27affe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_71289FC6CC27AFFE,
        GROUP_NAME,
        "count_java_a_f_0_9_71289fc6cc27affe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_71289fc6cc27affe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_71289fc6cc27affe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_71289fc6cc27affe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_71289fc6cc27affe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_71289fc6cc27affe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_71289fc6cc27affe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_71289fc6cc27affe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_71289fc6cc27affe)]
    #[bench::space_run(args = (8usize), setup = setup_native_71289fc6cc27affe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_71289fc6cc27affe)]
    #[bench::alternating(args = (10usize), setup = setup_native_71289fc6cc27affe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_71289fc6cc27affe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_71289fc6cc27affe)]
    fn native_71289fc6cc27affe(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_71289fc6cc27affe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71289fc6cc27affe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_71289FC6CC27AFFE,
        GROUP_NAME,
        "count_rust_a_f_0_9_71289fc6cc27affe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_71289fc6cc27affe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71289fc6cc27affe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71289fc6cc27affe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71289fc6cc27affe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71289fc6cc27affe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71289fc6cc27affe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71289fc6cc27affe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71289fc6cc27affe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71289fc6cc27affe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71289fc6cc27affe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71289fc6cc27affe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71289fc6cc27affe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71289fc6cc27affe)]
    fn rust_71289fc6cc27affe(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71289fc6cc27affe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71289fc6cc27affe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71289FC6CC27AFFE,
        GROUP_NAME,
        "count_rust_a_f_0_9_71289fc6cc27affe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71289fc6cc27affe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71289fc6cc27affe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71289fc6cc27affe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71289fc6cc27affe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71289fc6cc27affe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71289fc6cc27affe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71289fc6cc27affe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71289fc6cc27affe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71289fc6cc27affe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71289fc6cc27affe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71289fc6cc27affe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71289fc6cc27affe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71289fc6cc27affe)]
    fn reference_71289fc6cc27affe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71289fc6cc27affe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6573223472c62822(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6573223472C62822,
        GROUP_NAME,
        "count_java_s_d_s_bci_6573223472c62822"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6573223472c62822)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6573223472c62822)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6573223472c62822)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6573223472c62822)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6573223472c62822)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6573223472c62822)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6573223472c62822)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6573223472c62822)]
    #[bench::space_run(args = (8usize), setup = setup_native_6573223472c62822)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6573223472c62822)]
    #[bench::alternating(args = (10usize), setup = setup_native_6573223472c62822)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6573223472c62822)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6573223472c62822)]
    fn native_6573223472c62822(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6573223472c62822"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6573223472c62822(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6573223472C62822,
        GROUP_NAME,
        "count_rust_s_d_s_bci_6573223472c62822"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6573223472c62822)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6573223472c62822)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6573223472c62822)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6573223472c62822)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6573223472c62822)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6573223472c62822)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6573223472c62822)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6573223472c62822)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6573223472c62822)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6573223472c62822)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6573223472c62822)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6573223472c62822)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6573223472c62822)]
    fn rust_6573223472c62822(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6573223472c62822"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6573223472c62822(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6573223472C62822,
        GROUP_NAME,
        "count_rust_s_d_s_bci_6573223472c62822"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6573223472c62822)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6573223472c62822)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6573223472c62822)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6573223472c62822)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6573223472c62822)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6573223472c62822)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6573223472c62822)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6573223472c62822)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6573223472c62822)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6573223472c62822)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6573223472c62822)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6573223472c62822)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6573223472c62822)]
    fn reference_6573223472c62822(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6573223472c62822"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f34ec512dae42f78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F34EC512DAE42F78,
        GROUP_NAME,
        "count_java_0_9_kmb_f34ec512dae42f78"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f34ec512dae42f78)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f34ec512dae42f78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f34ec512dae42f78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f34ec512dae42f78)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f34ec512dae42f78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f34ec512dae42f78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f34ec512dae42f78)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f34ec512dae42f78)]
    #[bench::space_run(args = (8usize), setup = setup_native_f34ec512dae42f78)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f34ec512dae42f78)]
    #[bench::alternating(args = (10usize), setup = setup_native_f34ec512dae42f78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f34ec512dae42f78)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f34ec512dae42f78)]
    fn native_f34ec512dae42f78(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f34ec512dae42f78"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f34ec512dae42f78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F34EC512DAE42F78,
        GROUP_NAME,
        "count_rust_0_9_kmb_f34ec512dae42f78"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f34ec512dae42f78)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f34ec512dae42f78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f34ec512dae42f78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f34ec512dae42f78)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f34ec512dae42f78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f34ec512dae42f78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f34ec512dae42f78)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f34ec512dae42f78)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f34ec512dae42f78)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f34ec512dae42f78)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f34ec512dae42f78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f34ec512dae42f78)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f34ec512dae42f78)]
    fn rust_f34ec512dae42f78(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f34ec512dae42f78"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f34ec512dae42f78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F34EC512DAE42F78,
        GROUP_NAME,
        "count_rust_0_9_kmb_f34ec512dae42f78"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f34ec512dae42f78)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f34ec512dae42f78)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f34ec512dae42f78)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f34ec512dae42f78)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f34ec512dae42f78)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f34ec512dae42f78)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f34ec512dae42f78)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f34ec512dae42f78)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f34ec512dae42f78)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f34ec512dae42f78)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f34ec512dae42f78)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f34ec512dae42f78)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f34ec512dae42f78)]
    fn reference_f34ec512dae42f78(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f34ec512dae42f78"
        );
        std::hint::black_box(result)
    }
    fn setup_native_868405416325a996(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_868405416325A996,
        GROUP_NAME,
        "count_java_pattern_868405416325a996"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_868405416325a996)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_868405416325a996)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_868405416325a996)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_868405416325a996)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_868405416325a996)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_868405416325a996)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_868405416325a996)]
    #[bench::zero_run(args = (7usize), setup = setup_native_868405416325a996)]
    #[bench::space_run(args = (8usize), setup = setup_native_868405416325a996)]
    #[bench::newline_run(args = (9usize), setup = setup_native_868405416325a996)]
    #[bench::alternating(args = (10usize), setup = setup_native_868405416325a996)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_868405416325a996)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_868405416325a996)]
    fn native_868405416325a996(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_868405416325a996"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_868405416325a996(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_868405416325A996,
        GROUP_NAME,
        "count_rust_pattern_868405416325a996"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_868405416325a996)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_868405416325a996)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_868405416325a996)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_868405416325a996)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_868405416325a996)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_868405416325a996)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_868405416325a996)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_868405416325a996)]
    #[bench::space_run(args = (8usize), setup = setup_rust_868405416325a996)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_868405416325a996)]
    #[bench::alternating(args = (10usize), setup = setup_rust_868405416325a996)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_868405416325a996)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_868405416325a996)]
    fn rust_868405416325a996(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_868405416325a996"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_868405416325a996(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_868405416325A996,
        GROUP_NAME,
        "count_rust_pattern_868405416325a996"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_868405416325a996)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_868405416325a996)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_868405416325a996)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_868405416325a996)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_868405416325a996)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_868405416325a996)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_868405416325a996)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_868405416325a996)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_868405416325a996)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_868405416325a996)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_868405416325a996)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_868405416325a996)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_868405416325a996)]
    fn reference_868405416325a996(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_868405416325a996"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf4da26ed96df95c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF4DA26ED96DF95C,
        GROUP_NAME,
        "count_java_0_9_0_9_cf4da26ed96df95c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf4da26ed96df95c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf4da26ed96df95c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf4da26ed96df95c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf4da26ed96df95c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf4da26ed96df95c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf4da26ed96df95c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf4da26ed96df95c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf4da26ed96df95c)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf4da26ed96df95c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf4da26ed96df95c)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf4da26ed96df95c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf4da26ed96df95c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf4da26ed96df95c)]
    fn native_cf4da26ed96df95c(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf4da26ed96df95c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf4da26ed96df95c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF4DA26ED96DF95C,
        GROUP_NAME,
        "count_rust_0_9_0_9_cf4da26ed96df95c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf4da26ed96df95c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf4da26ed96df95c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf4da26ed96df95c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf4da26ed96df95c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf4da26ed96df95c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf4da26ed96df95c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf4da26ed96df95c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf4da26ed96df95c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf4da26ed96df95c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf4da26ed96df95c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf4da26ed96df95c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf4da26ed96df95c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf4da26ed96df95c)]
    fn rust_cf4da26ed96df95c(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf4da26ed96df95c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf4da26ed96df95c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF4DA26ED96DF95C,
        GROUP_NAME,
        "count_rust_0_9_0_9_cf4da26ed96df95c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf4da26ed96df95c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf4da26ed96df95c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf4da26ed96df95c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf4da26ed96df95c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf4da26ed96df95c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf4da26ed96df95c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf4da26ed96df95c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf4da26ed96df95c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf4da26ed96df95c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf4da26ed96df95c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf4da26ed96df95c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf4da26ed96df95c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf4da26ed96df95c)]
    fn reference_cf4da26ed96df95c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf4da26ed96df95c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ceb89095d4362182(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CEB89095D4362182,
        GROUP_NAME,
        "count_java_name_args_return_ceb89095d4362182"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ceb89095d4362182)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ceb89095d4362182)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ceb89095d4362182)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ceb89095d4362182)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ceb89095d4362182)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ceb89095d4362182)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ceb89095d4362182)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ceb89095d4362182)]
    #[bench::space_run(args = (8usize), setup = setup_native_ceb89095d4362182)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ceb89095d4362182)]
    #[bench::alternating(args = (10usize), setup = setup_native_ceb89095d4362182)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ceb89095d4362182)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ceb89095d4362182)]
    fn native_ceb89095d4362182(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ceb89095d4362182"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ceb89095d4362182(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CEB89095D4362182,
        GROUP_NAME,
        "count_rust_name_args_return_ceb89095d4362182"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ceb89095d4362182)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ceb89095d4362182)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ceb89095d4362182)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ceb89095d4362182)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ceb89095d4362182)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ceb89095d4362182)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ceb89095d4362182)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ceb89095d4362182)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ceb89095d4362182)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ceb89095d4362182)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ceb89095d4362182)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ceb89095d4362182)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ceb89095d4362182)]
    fn rust_ceb89095d4362182(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ceb89095d4362182"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ceb89095d4362182(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CEB89095D4362182,
        GROUP_NAME,
        "count_rust_name_args_return_ceb89095d4362182"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ceb89095d4362182)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ceb89095d4362182)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ceb89095d4362182)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ceb89095d4362182)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ceb89095d4362182)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ceb89095d4362182)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ceb89095d4362182)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ceb89095d4362182)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ceb89095d4362182)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ceb89095d4362182)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ceb89095d4362182)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ceb89095d4362182)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ceb89095d4362182)]
    fn reference_ceb89095d4362182(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ceb89095d4362182"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c264d14c45248efe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C264D14C45248EFE,
        GROUP_NAME,
        "count_java_pattern_c264d14c45248efe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c264d14c45248efe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c264d14c45248efe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c264d14c45248efe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c264d14c45248efe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c264d14c45248efe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c264d14c45248efe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c264d14c45248efe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c264d14c45248efe)]
    #[bench::space_run(args = (8usize), setup = setup_native_c264d14c45248efe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c264d14c45248efe)]
    #[bench::alternating(args = (10usize), setup = setup_native_c264d14c45248efe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c264d14c45248efe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c264d14c45248efe)]
    fn native_c264d14c45248efe(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c264d14c45248efe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c264d14c45248efe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C264D14C45248EFE,
        GROUP_NAME,
        "count_rust_pattern_c264d14c45248efe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c264d14c45248efe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c264d14c45248efe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c264d14c45248efe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c264d14c45248efe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c264d14c45248efe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c264d14c45248efe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c264d14c45248efe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c264d14c45248efe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c264d14c45248efe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c264d14c45248efe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c264d14c45248efe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c264d14c45248efe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c264d14c45248efe)]
    fn rust_c264d14c45248efe(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c264d14c45248efe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c264d14c45248efe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C264D14C45248EFE,
        GROUP_NAME,
        "count_rust_pattern_c264d14c45248efe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c264d14c45248efe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c264d14c45248efe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c264d14c45248efe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c264d14c45248efe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c264d14c45248efe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c264d14c45248efe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c264d14c45248efe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c264d14c45248efe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c264d14c45248efe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c264d14c45248efe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c264d14c45248efe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c264d14c45248efe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c264d14c45248efe)]
    fn reference_c264d14c45248efe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c264d14c45248efe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4813f00c7adab92a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4813F00C7ADAB92A,
        GROUP_NAME,
        "count_java_edu_umd_4813f00c7adab92a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4813f00c7adab92a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4813f00c7adab92a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4813f00c7adab92a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4813f00c7adab92a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4813f00c7adab92a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4813f00c7adab92a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4813f00c7adab92a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4813f00c7adab92a)]
    #[bench::space_run(args = (8usize), setup = setup_native_4813f00c7adab92a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4813f00c7adab92a)]
    #[bench::alternating(args = (10usize), setup = setup_native_4813f00c7adab92a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4813f00c7adab92a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4813f00c7adab92a)]
    fn native_4813f00c7adab92a(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4813f00c7adab92a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4813f00c7adab92a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4813F00C7ADAB92A,
        GROUP_NAME,
        "count_rust_edu_umd_4813f00c7adab92a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4813f00c7adab92a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4813f00c7adab92a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4813f00c7adab92a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4813f00c7adab92a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4813f00c7adab92a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4813f00c7adab92a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4813f00c7adab92a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4813f00c7adab92a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4813f00c7adab92a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4813f00c7adab92a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4813f00c7adab92a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4813f00c7adab92a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4813f00c7adab92a)]
    fn rust_4813f00c7adab92a(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4813f00c7adab92a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4813f00c7adab92a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4813F00C7ADAB92A,
        GROUP_NAME,
        "count_rust_edu_umd_4813f00c7adab92a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4813f00c7adab92a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4813f00c7adab92a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4813f00c7adab92a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4813f00c7adab92a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4813f00c7adab92a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4813f00c7adab92a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4813f00c7adab92a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4813f00c7adab92a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4813f00c7adab92a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4813f00c7adab92a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4813f00c7adab92a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4813f00c7adab92a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4813f00c7adab92a)]
    fn reference_4813f00c7adab92a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4813f00c7adab92a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4d66ea7bfd84f9a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4D66EA7BFD84F9A8,
        GROUP_NAME,
        "count_java_username_s_password_s_4d66ea7bfd84f9a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4d66ea7bfd84f9a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4d66ea7bfd84f9a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4d66ea7bfd84f9a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4d66ea7bfd84f9a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4d66ea7bfd84f9a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4d66ea7bfd84f9a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4d66ea7bfd84f9a8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4d66ea7bfd84f9a8)]
    #[bench::space_run(args = (8usize), setup = setup_native_4d66ea7bfd84f9a8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4d66ea7bfd84f9a8)]
    #[bench::alternating(args = (10usize), setup = setup_native_4d66ea7bfd84f9a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4d66ea7bfd84f9a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4d66ea7bfd84f9a8)]
    fn native_4d66ea7bfd84f9a8(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4d66ea7bfd84f9a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4d66ea7bfd84f9a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4D66EA7BFD84F9A8,
        GROUP_NAME,
        "count_rust_username_s_password_s_4d66ea7bfd84f9a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4d66ea7bfd84f9a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4d66ea7bfd84f9a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4d66ea7bfd84f9a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4d66ea7bfd84f9a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4d66ea7bfd84f9a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4d66ea7bfd84f9a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4d66ea7bfd84f9a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4d66ea7bfd84f9a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4d66ea7bfd84f9a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4d66ea7bfd84f9a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4d66ea7bfd84f9a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4d66ea7bfd84f9a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4d66ea7bfd84f9a8)]
    fn rust_4d66ea7bfd84f9a8(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4d66ea7bfd84f9a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4d66ea7bfd84f9a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4D66EA7BFD84F9A8,
        GROUP_NAME,
        "count_rust_username_s_password_s_4d66ea7bfd84f9a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4d66ea7bfd84f9a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4d66ea7bfd84f9a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4d66ea7bfd84f9a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4d66ea7bfd84f9a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4d66ea7bfd84f9a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4d66ea7bfd84f9a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4d66ea7bfd84f9a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4d66ea7bfd84f9a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4d66ea7bfd84f9a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4d66ea7bfd84f9a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4d66ea7bfd84f9a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4d66ea7bfd84f9a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4d66ea7bfd84f9a8)]
    fn reference_4d66ea7bfd84f9a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4d66ea7bfd84f9a8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2e0127af2765b614(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_2E0127AF2765B614, GROUP_NAME, "count_java_a_z_2e0127af2765b614")]
    #[bench::empty(args = (0usize), setup = setup_native_2e0127af2765b614)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2e0127af2765b614)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2e0127af2765b614)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2e0127af2765b614)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2e0127af2765b614)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2e0127af2765b614)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2e0127af2765b614)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2e0127af2765b614)]
    #[bench::space_run(args = (8usize), setup = setup_native_2e0127af2765b614)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2e0127af2765b614)]
    #[bench::alternating(args = (10usize), setup = setup_native_2e0127af2765b614)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2e0127af2765b614)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2e0127af2765b614)]
    fn native_2e0127af2765b614(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2e0127af2765b614"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e0127af2765b614(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2E0127AF2765B614, GROUP_NAME, "count_rust_a_z_2e0127af2765b614")]
    #[bench::empty(args = (0usize), setup = setup_rust_2e0127af2765b614)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e0127af2765b614)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e0127af2765b614)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e0127af2765b614)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e0127af2765b614)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e0127af2765b614)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e0127af2765b614)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e0127af2765b614)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e0127af2765b614)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e0127af2765b614)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e0127af2765b614)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e0127af2765b614)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e0127af2765b614)]
    fn rust_2e0127af2765b614(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e0127af2765b614"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e0127af2765b614(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E0127AF2765B614,
        GROUP_NAME,
        "count_rust_a_z_2e0127af2765b614"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e0127af2765b614)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e0127af2765b614)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e0127af2765b614)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e0127af2765b614)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e0127af2765b614)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e0127af2765b614)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e0127af2765b614)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e0127af2765b614)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e0127af2765b614)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e0127af2765b614)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e0127af2765b614)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e0127af2765b614)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e0127af2765b614)]
    fn reference_2e0127af2765b614(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e0127af2765b614"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6a743c8253ec92fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6A743C8253EC92FC,
        GROUP_NAME,
        "count_java_is_doctype_s_html_6a743c8253ec92fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6a743c8253ec92fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a743c8253ec92fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a743c8253ec92fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a743c8253ec92fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a743c8253ec92fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a743c8253ec92fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a743c8253ec92fc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a743c8253ec92fc)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a743c8253ec92fc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a743c8253ec92fc)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a743c8253ec92fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a743c8253ec92fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a743c8253ec92fc)]
    fn native_6a743c8253ec92fc(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a743c8253ec92fc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a743c8253ec92fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A743C8253EC92FC,
        GROUP_NAME,
        "count_rust_is_doctype_s_html_6a743c8253ec92fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a743c8253ec92fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a743c8253ec92fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a743c8253ec92fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a743c8253ec92fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a743c8253ec92fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a743c8253ec92fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a743c8253ec92fc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a743c8253ec92fc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a743c8253ec92fc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a743c8253ec92fc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a743c8253ec92fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a743c8253ec92fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a743c8253ec92fc)]
    fn rust_6a743c8253ec92fc(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a743c8253ec92fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a743c8253ec92fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A743C8253EC92FC,
        GROUP_NAME,
        "count_rust_is_doctype_s_html_6a743c8253ec92fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a743c8253ec92fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a743c8253ec92fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a743c8253ec92fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a743c8253ec92fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a743c8253ec92fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a743c8253ec92fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a743c8253ec92fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a743c8253ec92fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a743c8253ec92fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a743c8253ec92fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a743c8253ec92fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a743c8253ec92fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a743c8253ec92fc)]
    fn reference_6a743c8253ec92fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a743c8253ec92fc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d57dea2271605f90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D57DEA2271605F90,
        GROUP_NAME,
        "count_java_i_create_s_table_d57dea2271605f90"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d57dea2271605f90)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d57dea2271605f90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d57dea2271605f90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d57dea2271605f90)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d57dea2271605f90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d57dea2271605f90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d57dea2271605f90)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d57dea2271605f90)]
    #[bench::space_run(args = (8usize), setup = setup_native_d57dea2271605f90)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d57dea2271605f90)]
    #[bench::alternating(args = (10usize), setup = setup_native_d57dea2271605f90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d57dea2271605f90)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d57dea2271605f90)]
    fn native_d57dea2271605f90(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d57dea2271605f90"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d57dea2271605f90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D57DEA2271605F90,
        GROUP_NAME,
        "count_rust_i_create_s_table_d57dea2271605f90"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d57dea2271605f90)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d57dea2271605f90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d57dea2271605f90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d57dea2271605f90)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d57dea2271605f90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d57dea2271605f90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d57dea2271605f90)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d57dea2271605f90)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d57dea2271605f90)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d57dea2271605f90)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d57dea2271605f90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d57dea2271605f90)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d57dea2271605f90)]
    fn rust_d57dea2271605f90(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d57dea2271605f90"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d57dea2271605f90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D57DEA2271605F90,
        GROUP_NAME,
        "count_rust_i_create_s_table_d57dea2271605f90"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d57dea2271605f90)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d57dea2271605f90)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d57dea2271605f90)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d57dea2271605f90)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d57dea2271605f90)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d57dea2271605f90)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d57dea2271605f90)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d57dea2271605f90)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d57dea2271605f90)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d57dea2271605f90)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d57dea2271605f90)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d57dea2271605f90)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d57dea2271605f90)]
    fn reference_d57dea2271605f90(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d57dea2271605f90"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf779abccd058200(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF779ABCCD058200,
        GROUP_NAME,
        "count_java_a_za_z0_9_cf779abccd058200"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf779abccd058200)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf779abccd058200)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf779abccd058200)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf779abccd058200)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf779abccd058200)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf779abccd058200)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf779abccd058200)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf779abccd058200)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf779abccd058200)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf779abccd058200)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf779abccd058200)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf779abccd058200)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf779abccd058200)]
    fn native_cf779abccd058200(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf779abccd058200"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf779abccd058200(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF779ABCCD058200,
        GROUP_NAME,
        "count_rust_a_za_z0_9_cf779abccd058200"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf779abccd058200)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf779abccd058200)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf779abccd058200)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf779abccd058200)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf779abccd058200)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf779abccd058200)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf779abccd058200)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf779abccd058200)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf779abccd058200)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf779abccd058200)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf779abccd058200)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf779abccd058200)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf779abccd058200)]
    fn rust_cf779abccd058200(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf779abccd058200"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf779abccd058200(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF779ABCCD058200,
        GROUP_NAME,
        "count_rust_a_za_z0_9_cf779abccd058200"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf779abccd058200)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf779abccd058200)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf779abccd058200)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf779abccd058200)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf779abccd058200)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf779abccd058200)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf779abccd058200)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf779abccd058200)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf779abccd058200)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf779abccd058200)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf779abccd058200)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf779abccd058200)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf779abccd058200)]
    fn reference_cf779abccd058200(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf779abccd058200"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f51965158e284156(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F51965158E284156,
        GROUP_NAME,
        "count_java_a_za_z_f51965158e284156"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f51965158e284156)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f51965158e284156)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f51965158e284156)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f51965158e284156)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f51965158e284156)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f51965158e284156)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f51965158e284156)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f51965158e284156)]
    #[bench::space_run(args = (8usize), setup = setup_native_f51965158e284156)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f51965158e284156)]
    #[bench::alternating(args = (10usize), setup = setup_native_f51965158e284156)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f51965158e284156)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f51965158e284156)]
    fn native_f51965158e284156(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f51965158e284156"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f51965158e284156(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F51965158E284156,
        GROUP_NAME,
        "count_rust_a_za_z_f51965158e284156"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f51965158e284156)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f51965158e284156)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f51965158e284156)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f51965158e284156)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f51965158e284156)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f51965158e284156)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f51965158e284156)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f51965158e284156)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f51965158e284156)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f51965158e284156)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f51965158e284156)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f51965158e284156)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f51965158e284156)]
    fn rust_f51965158e284156(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f51965158e284156"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f51965158e284156(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F51965158E284156,
        GROUP_NAME,
        "count_rust_a_za_z_f51965158e284156"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f51965158e284156)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f51965158e284156)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f51965158e284156)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f51965158e284156)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f51965158e284156)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f51965158e284156)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f51965158e284156)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f51965158e284156)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f51965158e284156)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f51965158e284156)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f51965158e284156)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f51965158e284156)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f51965158e284156)]
    fn reference_f51965158e284156(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f51965158e284156"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9a2cb42b07f0a63e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9A2CB42B07F0A63E,
        GROUP_NAME,
        "count_java_a_za_z_9a2cb42b07f0a63e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9a2cb42b07f0a63e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9a2cb42b07f0a63e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9a2cb42b07f0a63e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9a2cb42b07f0a63e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9a2cb42b07f0a63e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9a2cb42b07f0a63e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9a2cb42b07f0a63e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9a2cb42b07f0a63e)]
    #[bench::space_run(args = (8usize), setup = setup_native_9a2cb42b07f0a63e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9a2cb42b07f0a63e)]
    #[bench::alternating(args = (10usize), setup = setup_native_9a2cb42b07f0a63e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9a2cb42b07f0a63e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9a2cb42b07f0a63e)]
    fn native_9a2cb42b07f0a63e(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9a2cb42b07f0a63e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9a2cb42b07f0a63e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9A2CB42B07F0A63E,
        GROUP_NAME,
        "count_rust_a_za_z_9a2cb42b07f0a63e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9a2cb42b07f0a63e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9a2cb42b07f0a63e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9a2cb42b07f0a63e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9a2cb42b07f0a63e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9a2cb42b07f0a63e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9a2cb42b07f0a63e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9a2cb42b07f0a63e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9a2cb42b07f0a63e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9a2cb42b07f0a63e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9a2cb42b07f0a63e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9a2cb42b07f0a63e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9a2cb42b07f0a63e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9a2cb42b07f0a63e)]
    fn rust_9a2cb42b07f0a63e(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9a2cb42b07f0a63e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a2cb42b07f0a63e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A2CB42B07F0A63E,
        GROUP_NAME,
        "count_rust_a_za_z_9a2cb42b07f0a63e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a2cb42b07f0a63e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a2cb42b07f0a63e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a2cb42b07f0a63e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a2cb42b07f0a63e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a2cb42b07f0a63e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a2cb42b07f0a63e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a2cb42b07f0a63e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a2cb42b07f0a63e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a2cb42b07f0a63e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a2cb42b07f0a63e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a2cb42b07f0a63e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a2cb42b07f0a63e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a2cb42b07f0a63e)]
    fn reference_9a2cb42b07f0a63e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a2cb42b07f0a63e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec6bef4b7c33a0dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_EC6BEF4B7C33A0DD, GROUP_NAME, "count_java_s_ec6bef4b7c33a0dd")]
    #[bench::empty(args = (0usize), setup = setup_native_ec6bef4b7c33a0dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec6bef4b7c33a0dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec6bef4b7c33a0dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec6bef4b7c33a0dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec6bef4b7c33a0dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec6bef4b7c33a0dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec6bef4b7c33a0dd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec6bef4b7c33a0dd)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec6bef4b7c33a0dd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec6bef4b7c33a0dd)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec6bef4b7c33a0dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec6bef4b7c33a0dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec6bef4b7c33a0dd)]
    fn native_ec6bef4b7c33a0dd(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec6bef4b7c33a0dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec6bef4b7c33a0dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EC6BEF4B7C33A0DD, GROUP_NAME, "count_rust_s_ec6bef4b7c33a0dd")]
    #[bench::empty(args = (0usize), setup = setup_rust_ec6bef4b7c33a0dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec6bef4b7c33a0dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec6bef4b7c33a0dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec6bef4b7c33a0dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec6bef4b7c33a0dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec6bef4b7c33a0dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec6bef4b7c33a0dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec6bef4b7c33a0dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec6bef4b7c33a0dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec6bef4b7c33a0dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec6bef4b7c33a0dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec6bef4b7c33a0dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec6bef4b7c33a0dd)]
    fn rust_ec6bef4b7c33a0dd(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec6bef4b7c33a0dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec6bef4b7c33a0dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC6BEF4B7C33A0DD,
        GROUP_NAME,
        "count_rust_s_ec6bef4b7c33a0dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec6bef4b7c33a0dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec6bef4b7c33a0dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec6bef4b7c33a0dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec6bef4b7c33a0dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec6bef4b7c33a0dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec6bef4b7c33a0dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec6bef4b7c33a0dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec6bef4b7c33a0dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec6bef4b7c33a0dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec6bef4b7c33a0dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec6bef4b7c33a0dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec6bef4b7c33a0dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec6bef4b7c33a0dd)]
    fn reference_ec6bef4b7c33a0dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec6bef4b7c33a0dd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_123bd6379ad9b443(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_123BD6379AD9B443,
        GROUP_NAME,
        "count_java_w_snapshot_a_z0_123bd6379ad9b443"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_123bd6379ad9b443)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_123bd6379ad9b443)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_123bd6379ad9b443)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_123bd6379ad9b443)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_123bd6379ad9b443)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_123bd6379ad9b443)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_123bd6379ad9b443)]
    #[bench::zero_run(args = (7usize), setup = setup_native_123bd6379ad9b443)]
    #[bench::space_run(args = (8usize), setup = setup_native_123bd6379ad9b443)]
    #[bench::newline_run(args = (9usize), setup = setup_native_123bd6379ad9b443)]
    #[bench::alternating(args = (10usize), setup = setup_native_123bd6379ad9b443)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_123bd6379ad9b443)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_123bd6379ad9b443)]
    fn native_123bd6379ad9b443(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_123bd6379ad9b443"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_123bd6379ad9b443(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_123BD6379AD9B443,
        GROUP_NAME,
        "count_rust_w_snapshot_a_z0_123bd6379ad9b443"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_123bd6379ad9b443)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_123bd6379ad9b443)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_123bd6379ad9b443)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_123bd6379ad9b443)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_123bd6379ad9b443)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_123bd6379ad9b443)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_123bd6379ad9b443)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_123bd6379ad9b443)]
    #[bench::space_run(args = (8usize), setup = setup_rust_123bd6379ad9b443)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_123bd6379ad9b443)]
    #[bench::alternating(args = (10usize), setup = setup_rust_123bd6379ad9b443)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_123bd6379ad9b443)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_123bd6379ad9b443)]
    fn rust_123bd6379ad9b443(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_123bd6379ad9b443"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_123bd6379ad9b443(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_123BD6379AD9B443,
        GROUP_NAME,
        "count_rust_w_snapshot_a_z0_123bd6379ad9b443"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_123bd6379ad9b443)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_123bd6379ad9b443)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_123bd6379ad9b443)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_123bd6379ad9b443)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_123bd6379ad9b443)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_123bd6379ad9b443)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_123bd6379ad9b443)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_123bd6379ad9b443)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_123bd6379ad9b443)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_123bd6379ad9b443)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_123bd6379ad9b443)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_123bd6379ad9b443)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_123bd6379ad9b443)]
    fn reference_123bd6379ad9b443(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_123bd6379ad9b443"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4d193dad86b6bfb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4D193DAD86B6BFB0,
        GROUP_NAME,
        "count_java_s_taskmanager_d_d_4d193dad86b6bfb0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4d193dad86b6bfb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4d193dad86b6bfb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4d193dad86b6bfb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4d193dad86b6bfb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4d193dad86b6bfb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4d193dad86b6bfb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4d193dad86b6bfb0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4d193dad86b6bfb0)]
    #[bench::space_run(args = (8usize), setup = setup_native_4d193dad86b6bfb0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4d193dad86b6bfb0)]
    #[bench::alternating(args = (10usize), setup = setup_native_4d193dad86b6bfb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4d193dad86b6bfb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4d193dad86b6bfb0)]
    fn native_4d193dad86b6bfb0(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4d193dad86b6bfb0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4d193dad86b6bfb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4D193DAD86B6BFB0,
        GROUP_NAME,
        "count_rust_s_taskmanager_d_d_4d193dad86b6bfb0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4d193dad86b6bfb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4d193dad86b6bfb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4d193dad86b6bfb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4d193dad86b6bfb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4d193dad86b6bfb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4d193dad86b6bfb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4d193dad86b6bfb0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4d193dad86b6bfb0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4d193dad86b6bfb0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4d193dad86b6bfb0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4d193dad86b6bfb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4d193dad86b6bfb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4d193dad86b6bfb0)]
    fn rust_4d193dad86b6bfb0(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4d193dad86b6bfb0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4d193dad86b6bfb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4D193DAD86B6BFB0,
        GROUP_NAME,
        "count_rust_s_taskmanager_d_d_4d193dad86b6bfb0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4d193dad86b6bfb0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4d193dad86b6bfb0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4d193dad86b6bfb0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4d193dad86b6bfb0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4d193dad86b6bfb0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4d193dad86b6bfb0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4d193dad86b6bfb0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4d193dad86b6bfb0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4d193dad86b6bfb0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4d193dad86b6bfb0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4d193dad86b6bfb0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4d193dad86b6bfb0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4d193dad86b6bfb0)]
    fn reference_4d193dad86b6bfb0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4d193dad86b6bfb0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_280b988e94ff180e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_280B988E94FF180E,
        GROUP_NAME,
        "count_java_s_href_280b988e94ff180e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_280b988e94ff180e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_280b988e94ff180e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_280b988e94ff180e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_280b988e94ff180e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_280b988e94ff180e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_280b988e94ff180e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_280b988e94ff180e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_280b988e94ff180e)]
    #[bench::space_run(args = (8usize), setup = setup_native_280b988e94ff180e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_280b988e94ff180e)]
    #[bench::alternating(args = (10usize), setup = setup_native_280b988e94ff180e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_280b988e94ff180e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_280b988e94ff180e)]
    fn native_280b988e94ff180e(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_280b988e94ff180e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_280b988e94ff180e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_280B988E94FF180E,
        GROUP_NAME,
        "count_rust_s_href_280b988e94ff180e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_280b988e94ff180e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_280b988e94ff180e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_280b988e94ff180e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_280b988e94ff180e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_280b988e94ff180e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_280b988e94ff180e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_280b988e94ff180e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_280b988e94ff180e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_280b988e94ff180e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_280b988e94ff180e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_280b988e94ff180e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_280b988e94ff180e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_280b988e94ff180e)]
    fn rust_280b988e94ff180e(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_280b988e94ff180e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_280b988e94ff180e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_280B988E94FF180E,
        GROUP_NAME,
        "count_rust_s_href_280b988e94ff180e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_280b988e94ff180e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_280b988e94ff180e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_280b988e94ff180e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_280b988e94ff180e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_280b988e94ff180e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_280b988e94ff180e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_280b988e94ff180e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_280b988e94ff180e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_280b988e94ff180e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_280b988e94ff180e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_280b988e94ff180e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_280b988e94ff180e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_280b988e94ff180e)]
    fn reference_280b988e94ff180e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_280b988e94ff180e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ac4ecc04ea5b0b18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AC4ECC04EA5B0B18,
        GROUP_NAME,
        "count_rust_pattern_ac4ecc04ea5b0b18"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ac4ecc04ea5b0b18)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac4ecc04ea5b0b18)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac4ecc04ea5b0b18)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac4ecc04ea5b0b18)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac4ecc04ea5b0b18)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac4ecc04ea5b0b18)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac4ecc04ea5b0b18)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac4ecc04ea5b0b18)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac4ecc04ea5b0b18)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac4ecc04ea5b0b18)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac4ecc04ea5b0b18)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac4ecc04ea5b0b18)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac4ecc04ea5b0b18)]
    fn rust_ac4ecc04ea5b0b18(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac4ecc04ea5b0b18"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac4ecc04ea5b0b18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC4ECC04EA5B0B18,
        GROUP_NAME,
        "count_rust_pattern_ac4ecc04ea5b0b18"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac4ecc04ea5b0b18)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac4ecc04ea5b0b18)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac4ecc04ea5b0b18)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac4ecc04ea5b0b18)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac4ecc04ea5b0b18)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac4ecc04ea5b0b18)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac4ecc04ea5b0b18)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac4ecc04ea5b0b18)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac4ecc04ea5b0b18)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac4ecc04ea5b0b18)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac4ecc04ea5b0b18)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac4ecc04ea5b0b18)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac4ecc04ea5b0b18)]
    fn reference_ac4ecc04ea5b0b18(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac4ecc04ea5b0b18"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dfd1404d2b062b67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DFD1404D2B062B67,
        GROUP_NAME,
        "count_java_d_name_dfd1404d2b062b67"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dfd1404d2b062b67)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dfd1404d2b062b67)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dfd1404d2b062b67)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dfd1404d2b062b67)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dfd1404d2b062b67)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dfd1404d2b062b67)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dfd1404d2b062b67)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dfd1404d2b062b67)]
    #[bench::space_run(args = (8usize), setup = setup_native_dfd1404d2b062b67)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dfd1404d2b062b67)]
    #[bench::alternating(args = (10usize), setup = setup_native_dfd1404d2b062b67)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dfd1404d2b062b67)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dfd1404d2b062b67)]
    fn native_dfd1404d2b062b67(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dfd1404d2b062b67"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dfd1404d2b062b67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DFD1404D2B062B67,
        GROUP_NAME,
        "count_rust_d_name_dfd1404d2b062b67"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dfd1404d2b062b67)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dfd1404d2b062b67)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dfd1404d2b062b67)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dfd1404d2b062b67)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dfd1404d2b062b67)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dfd1404d2b062b67)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dfd1404d2b062b67)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dfd1404d2b062b67)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dfd1404d2b062b67)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dfd1404d2b062b67)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dfd1404d2b062b67)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dfd1404d2b062b67)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dfd1404d2b062b67)]
    fn rust_dfd1404d2b062b67(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dfd1404d2b062b67"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dfd1404d2b062b67(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DFD1404D2B062B67,
        GROUP_NAME,
        "count_rust_d_name_dfd1404d2b062b67"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dfd1404d2b062b67)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dfd1404d2b062b67)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dfd1404d2b062b67)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dfd1404d2b062b67)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dfd1404d2b062b67)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dfd1404d2b062b67)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dfd1404d2b062b67)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dfd1404d2b062b67)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dfd1404d2b062b67)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dfd1404d2b062b67)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dfd1404d2b062b67)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dfd1404d2b062b67)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dfd1404d2b062b67)]
    fn reference_dfd1404d2b062b67(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dfd1404d2b062b67"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7358f56a408a8fae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7358F56A408A8FAE,
        GROUP_NAME,
        "count_java_compile_id_0_9_7358f56a408a8fae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7358f56a408a8fae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7358f56a408a8fae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7358f56a408a8fae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7358f56a408a8fae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7358f56a408a8fae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7358f56a408a8fae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7358f56a408a8fae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7358f56a408a8fae)]
    #[bench::space_run(args = (8usize), setup = setup_native_7358f56a408a8fae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7358f56a408a8fae)]
    #[bench::alternating(args = (10usize), setup = setup_native_7358f56a408a8fae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7358f56a408a8fae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7358f56a408a8fae)]
    fn native_7358f56a408a8fae(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7358f56a408a8fae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7358f56a408a8fae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7358F56A408A8FAE,
        GROUP_NAME,
        "count_rust_compile_id_0_9_7358f56a408a8fae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7358f56a408a8fae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7358f56a408a8fae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7358f56a408a8fae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7358f56a408a8fae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7358f56a408a8fae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7358f56a408a8fae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7358f56a408a8fae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7358f56a408a8fae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7358f56a408a8fae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7358f56a408a8fae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7358f56a408a8fae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7358f56a408a8fae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7358f56a408a8fae)]
    fn rust_7358f56a408a8fae(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7358f56a408a8fae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7358f56a408a8fae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7358F56A408A8FAE,
        GROUP_NAME,
        "count_rust_compile_id_0_9_7358f56a408a8fae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7358f56a408a8fae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7358f56a408a8fae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7358f56a408a8fae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7358f56a408a8fae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7358f56a408a8fae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7358f56a408a8fae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7358f56a408a8fae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7358f56a408a8fae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7358f56a408a8fae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7358f56a408a8fae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7358f56a408a8fae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7358f56a408a8fae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7358f56a408a8fae)]
    fn reference_7358f56a408a8fae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7358f56a408a8fae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3da7ae932f453cbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_3DA7AE932F453CBF, GROUP_NAME, "count_java_d_3da7ae932f453cbf")]
    #[bench::empty(args = (0usize), setup = setup_native_3da7ae932f453cbf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3da7ae932f453cbf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3da7ae932f453cbf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3da7ae932f453cbf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3da7ae932f453cbf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3da7ae932f453cbf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3da7ae932f453cbf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3da7ae932f453cbf)]
    #[bench::space_run(args = (8usize), setup = setup_native_3da7ae932f453cbf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3da7ae932f453cbf)]
    #[bench::alternating(args = (10usize), setup = setup_native_3da7ae932f453cbf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3da7ae932f453cbf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3da7ae932f453cbf)]
    fn native_3da7ae932f453cbf(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3da7ae932f453cbf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3da7ae932f453cbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3DA7AE932F453CBF, GROUP_NAME, "count_rust_d_3da7ae932f453cbf")]
    #[bench::empty(args = (0usize), setup = setup_rust_3da7ae932f453cbf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3da7ae932f453cbf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3da7ae932f453cbf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3da7ae932f453cbf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3da7ae932f453cbf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3da7ae932f453cbf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3da7ae932f453cbf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3da7ae932f453cbf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3da7ae932f453cbf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3da7ae932f453cbf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3da7ae932f453cbf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3da7ae932f453cbf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3da7ae932f453cbf)]
    fn rust_3da7ae932f453cbf(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3da7ae932f453cbf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3da7ae932f453cbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3DA7AE932F453CBF,
        GROUP_NAME,
        "count_rust_d_3da7ae932f453cbf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3da7ae932f453cbf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3da7ae932f453cbf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3da7ae932f453cbf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3da7ae932f453cbf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3da7ae932f453cbf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3da7ae932f453cbf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3da7ae932f453cbf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3da7ae932f453cbf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3da7ae932f453cbf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3da7ae932f453cbf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3da7ae932f453cbf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3da7ae932f453cbf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3da7ae932f453cbf)]
    fn reference_3da7ae932f453cbf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3da7ae932f453cbf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4112c14480d5684c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_4112C14480D5684C, GROUP_NAME, "count_java_d_d_4112c14480d5684c")]
    #[bench::empty(args = (0usize), setup = setup_native_4112c14480d5684c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4112c14480d5684c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4112c14480d5684c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4112c14480d5684c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4112c14480d5684c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4112c14480d5684c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4112c14480d5684c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4112c14480d5684c)]
    #[bench::space_run(args = (8usize), setup = setup_native_4112c14480d5684c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4112c14480d5684c)]
    #[bench::alternating(args = (10usize), setup = setup_native_4112c14480d5684c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4112c14480d5684c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4112c14480d5684c)]
    fn native_4112c14480d5684c(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4112c14480d5684c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4112c14480d5684c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4112C14480D5684C, GROUP_NAME, "count_rust_d_d_4112c14480d5684c")]
    #[bench::empty(args = (0usize), setup = setup_rust_4112c14480d5684c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4112c14480d5684c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4112c14480d5684c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4112c14480d5684c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4112c14480d5684c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4112c14480d5684c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4112c14480d5684c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4112c14480d5684c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4112c14480d5684c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4112c14480d5684c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4112c14480d5684c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4112c14480d5684c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4112c14480d5684c)]
    fn rust_4112c14480d5684c(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4112c14480d5684c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4112c14480d5684c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4112C14480D5684C,
        GROUP_NAME,
        "count_rust_d_d_4112c14480d5684c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4112c14480d5684c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4112c14480d5684c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4112c14480d5684c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4112c14480d5684c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4112c14480d5684c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4112c14480d5684c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4112c14480d5684c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4112c14480d5684c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4112c14480d5684c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4112c14480d5684c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4112c14480d5684c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4112c14480d5684c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4112c14480d5684c)]
    fn reference_4112c14480d5684c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4112c14480d5684c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4dee684fa66462b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4DEE684FA66462B4,
        GROUP_NAME,
        "count_java_p_cc_s_p_4dee684fa66462b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4dee684fa66462b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4dee684fa66462b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4dee684fa66462b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4dee684fa66462b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4dee684fa66462b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4dee684fa66462b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4dee684fa66462b4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4dee684fa66462b4)]
    #[bench::space_run(args = (8usize), setup = setup_native_4dee684fa66462b4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4dee684fa66462b4)]
    #[bench::alternating(args = (10usize), setup = setup_native_4dee684fa66462b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4dee684fa66462b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4dee684fa66462b4)]
    fn native_4dee684fa66462b4(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4dee684fa66462b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4dee684fa66462b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4DEE684FA66462B4,
        GROUP_NAME,
        "count_rust_p_cc_s_p_4dee684fa66462b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4dee684fa66462b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4dee684fa66462b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4dee684fa66462b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4dee684fa66462b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4dee684fa66462b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4dee684fa66462b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4dee684fa66462b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4dee684fa66462b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4dee684fa66462b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4dee684fa66462b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4dee684fa66462b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4dee684fa66462b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4dee684fa66462b4)]
    fn rust_4dee684fa66462b4(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4dee684fa66462b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4dee684fa66462b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4DEE684FA66462B4,
        GROUP_NAME,
        "count_rust_p_cc_s_p_4dee684fa66462b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4dee684fa66462b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4dee684fa66462b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4dee684fa66462b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4dee684fa66462b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4dee684fa66462b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4dee684fa66462b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4dee684fa66462b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4dee684fa66462b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4dee684fa66462b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4dee684fa66462b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4dee684fa66462b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4dee684fa66462b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4dee684fa66462b4)]
    fn reference_4dee684fa66462b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4dee684fa66462b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8107f033825589d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8107F033825589D7,
        GROUP_NAME,
        "count_java_d_x_d_8107f033825589d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8107f033825589d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8107f033825589d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8107f033825589d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8107f033825589d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8107f033825589d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8107f033825589d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8107f033825589d7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8107f033825589d7)]
    #[bench::space_run(args = (8usize), setup = setup_native_8107f033825589d7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8107f033825589d7)]
    #[bench::alternating(args = (10usize), setup = setup_native_8107f033825589d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8107f033825589d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8107f033825589d7)]
    fn native_8107f033825589d7(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8107f033825589d7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8107f033825589d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8107F033825589D7, GROUP_NAME, "count_rust_d_x_d_8107f033825589d7")]
    #[bench::empty(args = (0usize), setup = setup_rust_8107f033825589d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8107f033825589d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8107f033825589d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8107f033825589d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8107f033825589d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8107f033825589d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8107f033825589d7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8107f033825589d7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8107f033825589d7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8107f033825589d7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8107f033825589d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8107f033825589d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8107f033825589d7)]
    fn rust_8107f033825589d7(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8107f033825589d7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8107f033825589d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8107F033825589D7,
        GROUP_NAME,
        "count_rust_d_x_d_8107f033825589d7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8107f033825589d7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8107f033825589d7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8107f033825589d7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8107f033825589d7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8107f033825589d7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8107f033825589d7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8107f033825589d7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8107f033825589d7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8107f033825589d7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8107f033825589d7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8107f033825589d7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8107f033825589d7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8107f033825589d7)]
    fn reference_8107f033825589d7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8107f033825589d7"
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
                criterion::BenchmarkId::new(NATIVE_6E3E3DA24EE17E05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6e3e3da24ee17e05(regime);
                    bencher.iter(|| native_6e3e3da24ee17e05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E3E3DA24EE17E05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e3e3da24ee17e05(regime);
                    bencher.iter(|| rust_6e3e3da24ee17e05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E3E3DA24EE17E05.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e3e3da24ee17e05(regime);
                    bencher.iter(|| reference_6e3e3da24ee17e05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DF0BF7627077450A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_df0bf7627077450a(regime);
                    bencher.iter(|| native_df0bf7627077450a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF0BF7627077450A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df0bf7627077450a(regime);
                    bencher.iter(|| rust_df0bf7627077450a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF0BF7627077450A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df0bf7627077450a(regime);
                    bencher.iter(|| reference_df0bf7627077450a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1EAF4DB23D68962B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1eaf4db23d68962b(regime);
                    bencher.iter(|| native_1eaf4db23d68962b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1EAF4DB23D68962B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1eaf4db23d68962b(regime);
                    bencher.iter(|| rust_1eaf4db23d68962b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1EAF4DB23D68962B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1eaf4db23d68962b(regime);
                    bencher.iter(|| reference_1eaf4db23d68962b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4D91C72453FFA6E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4d91c72453ffa6e9(regime);
                    bencher.iter(|| native_4d91c72453ffa6e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4D91C72453FFA6E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4d91c72453ffa6e9(regime);
                    bencher.iter(|| rust_4d91c72453ffa6e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4D91C72453FFA6E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4d91c72453ffa6e9(regime);
                    bencher.iter(|| reference_4d91c72453ffa6e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E3088D3BA614BDF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e3088d3ba614bdf2(regime);
                    bencher.iter(|| native_e3088d3ba614bdf2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E3088D3BA614BDF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3088d3ba614bdf2(regime);
                    bencher.iter(|| rust_e3088d3ba614bdf2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3088D3BA614BDF2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3088d3ba614bdf2(regime);
                    bencher.iter(|| reference_e3088d3ba614bdf2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0B56507CF2695741.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0b56507cf2695741(regime);
                    bencher.iter(|| native_0b56507cf2695741(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0B56507CF2695741.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0b56507cf2695741(regime);
                    bencher.iter(|| rust_0b56507cf2695741(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B56507CF2695741.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b56507cf2695741(regime);
                    bencher.iter(|| reference_0b56507cf2695741(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_71289FC6CC27AFFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_71289fc6cc27affe(regime);
                    bencher.iter(|| native_71289fc6cc27affe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71289FC6CC27AFFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71289fc6cc27affe(regime);
                    bencher.iter(|| rust_71289fc6cc27affe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71289FC6CC27AFFE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71289fc6cc27affe(regime);
                    bencher.iter(|| reference_71289fc6cc27affe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6573223472C62822.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6573223472c62822(regime);
                    bencher.iter(|| native_6573223472c62822(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6573223472C62822.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6573223472c62822(regime);
                    bencher.iter(|| rust_6573223472c62822(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6573223472C62822.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6573223472c62822(regime);
                    bencher.iter(|| reference_6573223472c62822(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F34EC512DAE42F78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f34ec512dae42f78(regime);
                    bencher.iter(|| native_f34ec512dae42f78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F34EC512DAE42F78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f34ec512dae42f78(regime);
                    bencher.iter(|| rust_f34ec512dae42f78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F34EC512DAE42F78.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f34ec512dae42f78(regime);
                    bencher.iter(|| reference_f34ec512dae42f78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_868405416325A996.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_868405416325a996(regime);
                    bencher.iter(|| native_868405416325a996(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_868405416325A996.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_868405416325a996(regime);
                    bencher.iter(|| rust_868405416325a996(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_868405416325A996.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_868405416325a996(regime);
                    bencher.iter(|| reference_868405416325a996(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF4DA26ED96DF95C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf4da26ed96df95c(regime);
                    bencher.iter(|| native_cf4da26ed96df95c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF4DA26ED96DF95C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf4da26ed96df95c(regime);
                    bencher.iter(|| rust_cf4da26ed96df95c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF4DA26ED96DF95C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf4da26ed96df95c(regime);
                    bencher.iter(|| reference_cf4da26ed96df95c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CEB89095D4362182.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ceb89095d4362182(regime);
                    bencher.iter(|| native_ceb89095d4362182(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CEB89095D4362182.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ceb89095d4362182(regime);
                    bencher.iter(|| rust_ceb89095d4362182(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CEB89095D4362182.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ceb89095d4362182(regime);
                    bencher.iter(|| reference_ceb89095d4362182(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C264D14C45248EFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c264d14c45248efe(regime);
                    bencher.iter(|| native_c264d14c45248efe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C264D14C45248EFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c264d14c45248efe(regime);
                    bencher.iter(|| rust_c264d14c45248efe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C264D14C45248EFE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c264d14c45248efe(regime);
                    bencher.iter(|| reference_c264d14c45248efe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4813F00C7ADAB92A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4813f00c7adab92a(regime);
                    bencher.iter(|| native_4813f00c7adab92a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4813F00C7ADAB92A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4813f00c7adab92a(regime);
                    bencher.iter(|| rust_4813f00c7adab92a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4813F00C7ADAB92A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4813f00c7adab92a(regime);
                    bencher.iter(|| reference_4813f00c7adab92a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4D66EA7BFD84F9A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4d66ea7bfd84f9a8(regime);
                    bencher.iter(|| native_4d66ea7bfd84f9a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4D66EA7BFD84F9A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4d66ea7bfd84f9a8(regime);
                    bencher.iter(|| rust_4d66ea7bfd84f9a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4D66EA7BFD84F9A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4d66ea7bfd84f9a8(regime);
                    bencher.iter(|| reference_4d66ea7bfd84f9a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2E0127AF2765B614.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2e0127af2765b614(regime);
                    bencher.iter(|| native_2e0127af2765b614(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E0127AF2765B614.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e0127af2765b614(regime);
                    bencher.iter(|| rust_2e0127af2765b614(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E0127AF2765B614.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e0127af2765b614(regime);
                    bencher.iter(|| reference_2e0127af2765b614(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6A743C8253EC92FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a743c8253ec92fc(regime);
                    bencher.iter(|| native_6a743c8253ec92fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A743C8253EC92FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a743c8253ec92fc(regime);
                    bencher.iter(|| rust_6a743c8253ec92fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A743C8253EC92FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a743c8253ec92fc(regime);
                    bencher.iter(|| reference_6a743c8253ec92fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D57DEA2271605F90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d57dea2271605f90(regime);
                    bencher.iter(|| native_d57dea2271605f90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D57DEA2271605F90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d57dea2271605f90(regime);
                    bencher.iter(|| rust_d57dea2271605f90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D57DEA2271605F90.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d57dea2271605f90(regime);
                    bencher.iter(|| reference_d57dea2271605f90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF779ABCCD058200.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf779abccd058200(regime);
                    bencher.iter(|| native_cf779abccd058200(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF779ABCCD058200.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf779abccd058200(regime);
                    bencher.iter(|| rust_cf779abccd058200(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF779ABCCD058200.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf779abccd058200(regime);
                    bencher.iter(|| reference_cf779abccd058200(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F51965158E284156.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f51965158e284156(regime);
                    bencher.iter(|| native_f51965158e284156(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F51965158E284156.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f51965158e284156(regime);
                    bencher.iter(|| rust_f51965158e284156(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F51965158E284156.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f51965158e284156(regime);
                    bencher.iter(|| reference_f51965158e284156(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9A2CB42B07F0A63E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9a2cb42b07f0a63e(regime);
                    bencher.iter(|| native_9a2cb42b07f0a63e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9A2CB42B07F0A63E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9a2cb42b07f0a63e(regime);
                    bencher.iter(|| rust_9a2cb42b07f0a63e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A2CB42B07F0A63E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a2cb42b07f0a63e(regime);
                    bencher.iter(|| reference_9a2cb42b07f0a63e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC6BEF4B7C33A0DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec6bef4b7c33a0dd(regime);
                    bencher.iter(|| native_ec6bef4b7c33a0dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC6BEF4B7C33A0DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec6bef4b7c33a0dd(regime);
                    bencher.iter(|| rust_ec6bef4b7c33a0dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC6BEF4B7C33A0DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec6bef4b7c33a0dd(regime);
                    bencher.iter(|| reference_ec6bef4b7c33a0dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_123BD6379AD9B443.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_123bd6379ad9b443(regime);
                    bencher.iter(|| native_123bd6379ad9b443(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_123BD6379AD9B443.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_123bd6379ad9b443(regime);
                    bencher.iter(|| rust_123bd6379ad9b443(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_123BD6379AD9B443.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_123bd6379ad9b443(regime);
                    bencher.iter(|| reference_123bd6379ad9b443(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4D193DAD86B6BFB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4d193dad86b6bfb0(regime);
                    bencher.iter(|| native_4d193dad86b6bfb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4D193DAD86B6BFB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4d193dad86b6bfb0(regime);
                    bencher.iter(|| rust_4d193dad86b6bfb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4D193DAD86B6BFB0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4d193dad86b6bfb0(regime);
                    bencher.iter(|| reference_4d193dad86b6bfb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_280B988E94FF180E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_280b988e94ff180e(regime);
                    bencher.iter(|| native_280b988e94ff180e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_280B988E94FF180E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_280b988e94ff180e(regime);
                    bencher.iter(|| rust_280b988e94ff180e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_280B988E94FF180E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_280b988e94ff180e(regime);
                    bencher.iter(|| reference_280b988e94ff180e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AC4ECC04EA5B0B18.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac4ecc04ea5b0b18(regime);
                    bencher.iter(|| rust_ac4ecc04ea5b0b18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC4ECC04EA5B0B18.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac4ecc04ea5b0b18(regime);
                    bencher.iter(|| reference_ac4ecc04ea5b0b18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DFD1404D2B062B67.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dfd1404d2b062b67(regime);
                    bencher.iter(|| native_dfd1404d2b062b67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DFD1404D2B062B67.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dfd1404d2b062b67(regime);
                    bencher.iter(|| rust_dfd1404d2b062b67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DFD1404D2B062B67.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dfd1404d2b062b67(regime);
                    bencher.iter(|| reference_dfd1404d2b062b67(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7358F56A408A8FAE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7358f56a408a8fae(regime);
                    bencher.iter(|| native_7358f56a408a8fae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7358F56A408A8FAE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7358f56a408a8fae(regime);
                    bencher.iter(|| rust_7358f56a408a8fae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7358F56A408A8FAE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7358f56a408a8fae(regime);
                    bencher.iter(|| reference_7358f56a408a8fae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3DA7AE932F453CBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3da7ae932f453cbf(regime);
                    bencher.iter(|| native_3da7ae932f453cbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3DA7AE932F453CBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3da7ae932f453cbf(regime);
                    bencher.iter(|| rust_3da7ae932f453cbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3DA7AE932F453CBF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3da7ae932f453cbf(regime);
                    bencher.iter(|| reference_3da7ae932f453cbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4112C14480D5684C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4112c14480d5684c(regime);
                    bencher.iter(|| native_4112c14480d5684c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4112C14480D5684C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4112c14480d5684c(regime);
                    bencher.iter(|| rust_4112c14480d5684c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4112C14480D5684C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4112c14480d5684c(regime);
                    bencher.iter(|| reference_4112c14480d5684c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4DEE684FA66462B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4dee684fa66462b4(regime);
                    bencher.iter(|| native_4dee684fa66462b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4DEE684FA66462B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4dee684fa66462b4(regime);
                    bencher.iter(|| rust_4dee684fa66462b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4DEE684FA66462B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4dee684fa66462b4(regime);
                    bencher.iter(|| reference_4dee684fa66462b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8107F033825589D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8107f033825589d7(regime);
                    bencher.iter(|| native_8107f033825589d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8107F033825589D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8107f033825589d7(regime);
                    bencher.iter(|| rust_8107f033825589d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8107F033825589D7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8107f033825589d7(regime);
                    bencher.iter(|| reference_8107f033825589d7(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_6E3E3DA24EE17E05 , RUST_6E3E3DA24EE17E05 , REFERENCE_6E3E3DA24EE17E05 , NATIVE_DF0BF7627077450A , RUST_DF0BF7627077450A , REFERENCE_DF0BF7627077450A , NATIVE_1EAF4DB23D68962B , RUST_1EAF4DB23D68962B , REFERENCE_1EAF4DB23D68962B , NATIVE_4D91C72453FFA6E9 , RUST_4D91C72453FFA6E9 , REFERENCE_4D91C72453FFA6E9 , NATIVE_E3088D3BA614BDF2 , RUST_E3088D3BA614BDF2 , REFERENCE_E3088D3BA614BDF2 , NATIVE_0B56507CF2695741 , RUST_0B56507CF2695741 , REFERENCE_0B56507CF2695741 , NATIVE_71289FC6CC27AFFE , RUST_71289FC6CC27AFFE , REFERENCE_71289FC6CC27AFFE , NATIVE_6573223472C62822 , RUST_6573223472C62822 , REFERENCE_6573223472C62822 , NATIVE_F34EC512DAE42F78 , RUST_F34EC512DAE42F78 , REFERENCE_F34EC512DAE42F78 , NATIVE_868405416325A996 , RUST_868405416325A996 , REFERENCE_868405416325A996 , NATIVE_CF4DA26ED96DF95C , RUST_CF4DA26ED96DF95C , REFERENCE_CF4DA26ED96DF95C , NATIVE_CEB89095D4362182 , RUST_CEB89095D4362182 , REFERENCE_CEB89095D4362182 , NATIVE_C264D14C45248EFE , RUST_C264D14C45248EFE , REFERENCE_C264D14C45248EFE , NATIVE_4813F00C7ADAB92A , RUST_4813F00C7ADAB92A , REFERENCE_4813F00C7ADAB92A , NATIVE_4D66EA7BFD84F9A8 , RUST_4D66EA7BFD84F9A8 , REFERENCE_4D66EA7BFD84F9A8 , NATIVE_2E0127AF2765B614 , RUST_2E0127AF2765B614 , REFERENCE_2E0127AF2765B614 , NATIVE_6A743C8253EC92FC , RUST_6A743C8253EC92FC , REFERENCE_6A743C8253EC92FC , NATIVE_D57DEA2271605F90 , RUST_D57DEA2271605F90 , REFERENCE_D57DEA2271605F90 , NATIVE_CF779ABCCD058200 , RUST_CF779ABCCD058200 , REFERENCE_CF779ABCCD058200 , NATIVE_F51965158E284156 , RUST_F51965158E284156 , REFERENCE_F51965158E284156 , NATIVE_9A2CB42B07F0A63E , RUST_9A2CB42B07F0A63E , REFERENCE_9A2CB42B07F0A63E , NATIVE_EC6BEF4B7C33A0DD , RUST_EC6BEF4B7C33A0DD , REFERENCE_EC6BEF4B7C33A0DD , NATIVE_123BD6379AD9B443 , RUST_123BD6379AD9B443 , REFERENCE_123BD6379AD9B443 , NATIVE_4D193DAD86B6BFB0 , RUST_4D193DAD86B6BFB0 , REFERENCE_4D193DAD86B6BFB0 , NATIVE_280B988E94FF180E , RUST_280B988E94FF180E , REFERENCE_280B988E94FF180E , RUST_AC4ECC04EA5B0B18 , REFERENCE_AC4ECC04EA5B0B18 , NATIVE_DFD1404D2B062B67 , RUST_DFD1404D2B062B67 , REFERENCE_DFD1404D2B062B67 , NATIVE_7358F56A408A8FAE , RUST_7358F56A408A8FAE , REFERENCE_7358F56A408A8FAE , NATIVE_3DA7AE932F453CBF , RUST_3DA7AE932F453CBF , REFERENCE_3DA7AE932F453CBF , NATIVE_4112C14480D5684C , RUST_4112C14480D5684C , REFERENCE_4112C14480D5684C , NATIVE_4DEE684FA66462B4 , RUST_4DEE684FA66462B4 , REFERENCE_4DEE684FA66462B4 , NATIVE_8107F033825589D7 , RUST_8107F033825589D7 , REFERENCE_8107F033825589D7] , } , } ,);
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
