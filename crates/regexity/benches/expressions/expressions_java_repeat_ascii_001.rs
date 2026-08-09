//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_repeat_ascii_001";
regexity::regex!(
    Native0,
    "=\\?([0-9a-zA-Z-_]+)\\?Q\\?([!->@-~]+)\\?=",
    dialect = Java
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "=\\?([0-9a-zA-Z-_]+)\\?Q\\?([!->@-~]+)\\?=",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\u{1b}\\[([0-9;]*)[a-zA-Z]", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\u{1b}\\[([0-9;]*)[a-zA-Z]", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\[([0-9;]*)m", dialect = Java);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\[([0-9;]*)m", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "'('?)", dialect = Java);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "'('?)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "-[A-Z][a-z]{3}", dialect = Java);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "-[A-Z][a-z]{3}", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "Ljava/nio/[A-Za-z]+Buffer;", dialect = Java);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "Ljava/nio/[A-Za-z]+Buffer;", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "\\(\\)Ljava/nio/[A-Za-z]+Buffer;", dialect = Java);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "\\(\\)Ljava/nio/[A-Za-z]+Buffer;", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "&[a-zA-Z]+;", dialect = Java);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "&[a-zA-Z]+;", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\$[A-Z0-9_ $]+\\$[1-9][0-9]*", dialect = Java);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\$[A-Z0-9_ $]+\\$[1-9][0-9]*", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "dn[0-9]+-a-[0-9]+-r-[0-9]+", dialect = Java);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "dn[0-9]+-a-[0-9]+-r-[0-9]+", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\\[INFO\\] \\[[A-Za-z0-9-_]+:[A-Za-z0-9-_]+ \\{execution: [A-Za-z0-9-_]+\\}\\]",
    dialect = Java
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "\\[INFO\\] \\[[A-Za-z0-9-_]+:[A-Za-z0-9-_]+ \\{execution: [A-Za-z0-9-_]+\\}\\]",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "\\.\\.+", dialect = Java);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\.\\.+", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\$[a-f0-9]{4}", dialect = Java);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\$[a-f0-9]{4}", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "spiffe://[a-z0-9.\\-_]*", dialect = Java);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "spiffe://[a-z0-9.\\-_]*", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "CLAIM\\.<[A-Z]*>", dialect = Java);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "CLAIM\\.<[A-Z]*>", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "_[a-zA-Z-_]*\\.properties", dialect = Java);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "_[a-zA-Z-_]*\\.properties", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "[a-zA-Z0-9-_/]+", dialect = Java);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "[a-zA-Z0-9-_/]+", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "[\\x23-\\x5B\\x5D-\\x7E\\x21]+", dialect = Java);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "[\\x23-\\x5B\\x5D-\\x7E\\x21]+", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "[a-z_]+", dialect = Java);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "[a-z_]+", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "[a-zA-Z0-9_.+-]+", dialect = Java);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "[a-zA-Z0-9_.+-]+", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "[\\[\\]\\$\\-._a-zA-Z0-9]+", dialect = Java);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "[\\[\\]\\$\\-._a-zA-Z0-9]+", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "[a-zA-Z0-9\\:\\-_\\.]+", dialect = Java);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "[a-zA-Z0-9\\:\\-_\\.]+", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "[a-zA-Z0-9_-]+", dialect = Java);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "[a-zA-Z0-9_-]+", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "[a-zA-Z0-9\\._\\-]+", dialect = Java);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "[a-zA-Z0-9\\._\\-]+", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "[a-z0-9_]+", dialect = Java);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "[a-z0-9_]+", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "[/:\"*?<>|# ,\\\\]+", dialect = Java);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "[/:\"*?<>|# ,\\\\]+", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "[a-z\\-]+", dialect = Java);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "[a-z\\-]+", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "[A-Za-z0-9_\\-.]+", dialect = Java);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "[A-Za-z0-9_\\-.]+", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "[a-zA-Z0-9!#$%&'*+\\-.\\^_`|~]+", dialect = Java);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "[a-zA-Z0-9!#$%&'*+\\-.\\^_`|~]+", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "[A-Za-z0-9+=/_\\-.]+", dialect = Java);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "[A-Za-z0-9+=/_\\-.]+", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "[A-Z]{2,}", dialect = Java);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "[A-Z]{2,}", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "[ \t\n,|]+", dialect = Java);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "[ \t\n,|]+", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 4500usize,
        id: "6b3533e0ef2a7d39",
        pattern: "=\\?([0-9a-zA-Z-_]+)\\?Q\\?([!->@-~]+)\\?=",
        engine: "Java Pattern",
        url: "https://github.com/spring-projects/spring-framework/blob/b28569119fe7193adb4035d156b00b701c810a89/spring-web/src/main/java/org/springframework/http/ContentDisposition.java",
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
        index: 80usize,
        id: "dbf965ae4d11a36d",
        pattern: "\u{1b}\\[([0-9;]*)[a-zA-Z]",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/server-spi/src/main/java/org/keycloak/utils/StringUtil.java",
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
        index: 7338usize,
        id: "3e5b29d23117ed77",
        pattern: "\\[([0-9;]*)m",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/server-spi/src/main/java/org/keycloak/utils/StringUtil.java",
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
        index: 463usize,
        id: "57df50429976f783",
        pattern: "'('?)",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/services/resources/account/AccountConsole.java",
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
        index: 3369usize,
        id: "fd2656b9be3b2df9",
        pattern: "-[A-Z][a-z]{3}",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/jdk/src/classes/build/tools/cldrconverter/CLDRConverter.java",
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
        index: 4941usize,
        id: "02ae79a798e171e7",
        pattern: "Ljava/nio/[A-Za-z]+Buffer;",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/main/java/edu/umd/cs/findbugs/detect/FindReturnRef.java",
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
        index: 6524usize,
        id: "7b0053e4f4c6fa78",
        pattern: "\\(\\)Ljava/nio/[A-Za-z]+Buffer;",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/main/java/edu/umd/cs/findbugs/detect/FindReturnRef.java",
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
        index: 445usize,
        id: "7cce60fb349e3e1f",
        pattern: "&[a-zA-Z]+;",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/misc/theme-verifier/src/main/java/org/keycloak/themeverifier/VerifyMessageProperties.java",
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
        index: 6274usize,
        id: "705342d3050107f8",
        pattern: "\\$[A-Z0-9_ $]+\\$[1-9][0-9]*",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-table/flink-table-common/src/main/java/org/apache/flink/table/functions/BuiltInFunctionDefinition.java",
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
        index: 13216usize,
        id: "909ec3804a563441",
        pattern: "dn[0-9]+-a-[0-9]+-r-[0-9]+",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-tools/hadoop-dynamometer/hadoop-dynamometer-infra/src/main/java/org/apache/hadoop/tools/dynamometer/DynoConstants.java",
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
        index: 7389usize,
        id: "1ff9fabc255b9512",
        pattern: "\\[INFO\\] \\[[A-Za-z0-9-_]+:[A-Za-z0-9-_]+ \\{execution: [A-Za-z0-9-_]+\\}\\]",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/tasks/_maven/MavenMojoNote.java",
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
        index: 6701usize,
        id: "9aff1ba452a6826a",
        pattern: "\\.\\.+",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/tools/stress/src/org/apache/cassandra/stress/settings/OptionDistribution.java",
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
        index: 6275usize,
        id: "9bf6b65f79f3dbb3",
        pattern: "\\$[a-f0-9]{4}",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/jenkins/model/IdStrategy.java",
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
        index: 13755usize,
        id: "8f9d54f141786fbe",
        pattern: "spiffe://[a-z0-9.\\-_]*",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/broker/spiffe/SpiffeIdentityProviderConfig.java",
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
        index: 4737usize,
        id: "7d06b817239d654b",
        pattern: "CLAIM\\.<[A-Z]*>",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/misc/theme-verifier/src/main/java/org/keycloak/themeverifier/VerifyMessageProperties.java",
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
        index: 12992usize,
        id: "f352e36b602558cf",
        pattern: "_[a-zA-Z-_]*\\.properties",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/misc/theme-verifier/src/main/java/org/keycloak/themeverifier/VerifyMessageProperties.java",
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
        index: 6151usize,
        id: "0f93621d3386c6b9",
        pattern: "[a-zA-Z0-9-_/]+",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/main/java/edu/umd/cs/findbugs/util/LaunchBrowser.java",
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
        index: 5838usize,
        id: "1d9a6c3e41582cb0",
        pattern: "[\\x23-\\x5B\\x5D-\\x7E\\x21]+",
        engine: "Java Pattern",
        url: "https://github.com/apache/kafka/blob/74e37d733b9515823c5100ce30ad1211f25a6b3f/clients/src/main/java/org/apache/kafka/common/security/oauthbearer/internals/unsecured/OAuthBearerScopeUtils.java",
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
        index: 6209usize,
        id: "26326666b6c87537",
        pattern: "[a-z_]+",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/server/src/main/java/org/elasticsearch/node/NodeService.java",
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
        index: 6167usize,
        id: "4cae9b65b13f8fdd",
        pattern: "[a-zA-Z0-9_.+-]+",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/service/snapshot/SnapshotOptions.java",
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
        index: 5642usize,
        id: "8381e517e54c8542",
        pattern: "[\\[\\]\\$\\-._a-zA-Z0-9]+",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/quarkus/runtime/src/main/java/org/keycloak/quarkus/runtime/configuration/mappers/WildcardPropertyMapper.java",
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
        index: 6158usize,
        id: "95b7688bffa779f4",
        pattern: "[a-zA-Z0-9\\:\\-_\\.]+",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/theme/KeycloakSanitizerPolicy.java",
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
        index: 6166usize,
        id: "981db3bef13f2df4",
        pattern: "[a-zA-Z0-9_-]+",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.security.jgss/share/classes/sun/security/krb5/Config.java",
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
        index: 6157usize,
        id: "b527f14dbd7ec574",
        pattern: "[a-zA-Z0-9\\._\\-]+",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/userprofile/config/UPConfigUtils.java",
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
        index: 6144usize,
        id: "c126de9cf2a251d1",
        pattern: "[a-z0-9_]+",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/tools/stress/src/org/apache/cassandra/stress/StressProfile.java",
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
        index: 5467usize,
        id: "ccdee5f2f0049cdb",
        pattern: "[/:\"*?<>|# ,\\\\]+",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/server/src/main/java/org/elasticsearch/common/IndexNameGenerator.java",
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
        index: 6193usize,
        id: "d170c4925835a801",
        pattern: "[a-z\\-]+",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-table/flink-table-planner/src/main/java/org/apache/flink/table/planner/plan/nodes/exec/ExecNodeContext.java",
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
        index: 5584usize,
        id: "db14c1ae1c31dce8",
        pattern: "[A-Za-z0-9_\\-.]+",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/server/src/main/java/org/elasticsearch/common/settings/KeyStoreWrapper.java",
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
        index: 6147usize,
        id: "dbffabe84167c631",
        pattern: "[a-zA-Z0-9!#$%&'*+\\-.\\^_`|~]+",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/server/src/main/java/org/elasticsearch/rest/RestRequest.java",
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
        index: 5581usize,
        id: "e713d1125f62cc65",
        pattern: "[A-Za-z0-9+=/_\\-.]+",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/spellchecker/src/com/intellij/spellchecker/inspections/PlainTextSplitter.java",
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
        index: 5579usize,
        id: "e99dc10f0e489653",
        pattern: "[A-Z]{2,}",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/grid/core-impl/src/extractors/FormatBasedExtractor.java",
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
        index: 5280usize,
        id: "ecd1df8c3c9727a1",
        pattern: "[ \t\n,|]+",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/ProxyConfiguration.java",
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
    fn setup_rust_6b3533e0ef2a7d39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6B3533E0EF2A7D39,
        GROUP_NAME,
        "count_rust_0_9a_za_z_6b3533e0ef2a7d39"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6b3533e0ef2a7d39)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6b3533e0ef2a7d39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6b3533e0ef2a7d39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6b3533e0ef2a7d39)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6b3533e0ef2a7d39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6b3533e0ef2a7d39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6b3533e0ef2a7d39)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6b3533e0ef2a7d39)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6b3533e0ef2a7d39)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6b3533e0ef2a7d39)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6b3533e0ef2a7d39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6b3533e0ef2a7d39)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6b3533e0ef2a7d39)]
    fn rust_6b3533e0ef2a7d39(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6b3533e0ef2a7d39"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6b3533e0ef2a7d39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6B3533E0EF2A7D39,
        GROUP_NAME,
        "count_rust_0_9a_za_z_6b3533e0ef2a7d39"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6b3533e0ef2a7d39)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6b3533e0ef2a7d39)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6b3533e0ef2a7d39)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6b3533e0ef2a7d39)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6b3533e0ef2a7d39)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6b3533e0ef2a7d39)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6b3533e0ef2a7d39)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6b3533e0ef2a7d39)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6b3533e0ef2a7d39)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6b3533e0ef2a7d39)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6b3533e0ef2a7d39)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6b3533e0ef2a7d39)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6b3533e0ef2a7d39)]
    fn reference_6b3533e0ef2a7d39(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6b3533e0ef2a7d39"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dbf965ae4d11a36d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DBF965AE4D11A36D,
        GROUP_NAME,
        "count_rust_0_9_a_za_dbf965ae4d11a36d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dbf965ae4d11a36d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dbf965ae4d11a36d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dbf965ae4d11a36d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dbf965ae4d11a36d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dbf965ae4d11a36d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dbf965ae4d11a36d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dbf965ae4d11a36d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dbf965ae4d11a36d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dbf965ae4d11a36d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dbf965ae4d11a36d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dbf965ae4d11a36d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dbf965ae4d11a36d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dbf965ae4d11a36d)]
    fn rust_dbf965ae4d11a36d(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dbf965ae4d11a36d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dbf965ae4d11a36d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DBF965AE4D11A36D,
        GROUP_NAME,
        "count_rust_0_9_a_za_dbf965ae4d11a36d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dbf965ae4d11a36d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dbf965ae4d11a36d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dbf965ae4d11a36d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dbf965ae4d11a36d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dbf965ae4d11a36d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dbf965ae4d11a36d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dbf965ae4d11a36d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dbf965ae4d11a36d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dbf965ae4d11a36d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dbf965ae4d11a36d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dbf965ae4d11a36d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dbf965ae4d11a36d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dbf965ae4d11a36d)]
    fn reference_dbf965ae4d11a36d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dbf965ae4d11a36d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3e5b29d23117ed77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3E5B29D23117ED77, GROUP_NAME, "count_rust_0_9_m_3e5b29d23117ed77")]
    #[bench::empty(args = (0usize), setup = setup_rust_3e5b29d23117ed77)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3e5b29d23117ed77)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3e5b29d23117ed77)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3e5b29d23117ed77)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3e5b29d23117ed77)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3e5b29d23117ed77)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3e5b29d23117ed77)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3e5b29d23117ed77)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3e5b29d23117ed77)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3e5b29d23117ed77)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3e5b29d23117ed77)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3e5b29d23117ed77)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3e5b29d23117ed77)]
    fn rust_3e5b29d23117ed77(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3e5b29d23117ed77"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e5b29d23117ed77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E5B29D23117ED77,
        GROUP_NAME,
        "count_rust_0_9_m_3e5b29d23117ed77"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e5b29d23117ed77)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e5b29d23117ed77)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e5b29d23117ed77)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e5b29d23117ed77)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e5b29d23117ed77)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e5b29d23117ed77)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e5b29d23117ed77)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e5b29d23117ed77)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e5b29d23117ed77)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e5b29d23117ed77)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e5b29d23117ed77)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e5b29d23117ed77)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e5b29d23117ed77)]
    fn reference_3e5b29d23117ed77(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e5b29d23117ed77"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_57df50429976f783(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_57DF50429976F783,
        GROUP_NAME,
        "count_rust_pattern_57df50429976f783"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_57df50429976f783)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_57df50429976f783)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_57df50429976f783)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_57df50429976f783)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_57df50429976f783)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_57df50429976f783)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_57df50429976f783)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_57df50429976f783)]
    #[bench::space_run(args = (8usize), setup = setup_rust_57df50429976f783)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_57df50429976f783)]
    #[bench::alternating(args = (10usize), setup = setup_rust_57df50429976f783)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_57df50429976f783)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_57df50429976f783)]
    fn rust_57df50429976f783(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_57df50429976f783"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57df50429976f783(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57DF50429976F783,
        GROUP_NAME,
        "count_rust_pattern_57df50429976f783"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57df50429976f783)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57df50429976f783)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57df50429976f783)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57df50429976f783)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57df50429976f783)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57df50429976f783)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57df50429976f783)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57df50429976f783)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57df50429976f783)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57df50429976f783)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57df50429976f783)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57df50429976f783)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57df50429976f783)]
    fn reference_57df50429976f783(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57df50429976f783"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fd2656b9be3b2df9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FD2656B9BE3B2DF9,
        GROUP_NAME,
        "count_rust_a_z_a_z_fd2656b9be3b2df9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fd2656b9be3b2df9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fd2656b9be3b2df9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fd2656b9be3b2df9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fd2656b9be3b2df9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fd2656b9be3b2df9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fd2656b9be3b2df9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fd2656b9be3b2df9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fd2656b9be3b2df9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fd2656b9be3b2df9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fd2656b9be3b2df9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fd2656b9be3b2df9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fd2656b9be3b2df9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fd2656b9be3b2df9)]
    fn rust_fd2656b9be3b2df9(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fd2656b9be3b2df9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fd2656b9be3b2df9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FD2656B9BE3B2DF9,
        GROUP_NAME,
        "count_rust_a_z_a_z_fd2656b9be3b2df9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fd2656b9be3b2df9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fd2656b9be3b2df9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fd2656b9be3b2df9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fd2656b9be3b2df9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fd2656b9be3b2df9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fd2656b9be3b2df9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fd2656b9be3b2df9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fd2656b9be3b2df9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fd2656b9be3b2df9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fd2656b9be3b2df9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fd2656b9be3b2df9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fd2656b9be3b2df9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fd2656b9be3b2df9)]
    fn reference_fd2656b9be3b2df9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fd2656b9be3b2df9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02ae79a798e171e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_02AE79A798E171E7,
        GROUP_NAME,
        "count_rust_ljava_nio_a_za_02ae79a798e171e7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_02ae79a798e171e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02ae79a798e171e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02ae79a798e171e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02ae79a798e171e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02ae79a798e171e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02ae79a798e171e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02ae79a798e171e7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02ae79a798e171e7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02ae79a798e171e7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02ae79a798e171e7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02ae79a798e171e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02ae79a798e171e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02ae79a798e171e7)]
    fn rust_02ae79a798e171e7(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02ae79a798e171e7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02ae79a798e171e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02AE79A798E171E7,
        GROUP_NAME,
        "count_rust_ljava_nio_a_za_02ae79a798e171e7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02ae79a798e171e7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02ae79a798e171e7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02ae79a798e171e7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02ae79a798e171e7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02ae79a798e171e7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02ae79a798e171e7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02ae79a798e171e7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02ae79a798e171e7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02ae79a798e171e7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02ae79a798e171e7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02ae79a798e171e7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02ae79a798e171e7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02ae79a798e171e7)]
    fn reference_02ae79a798e171e7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02ae79a798e171e7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b0053e4f4c6fa78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B0053E4F4C6FA78,
        GROUP_NAME,
        "count_rust_ljava_nio_a_za_7b0053e4f4c6fa78"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b0053e4f4c6fa78)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b0053e4f4c6fa78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b0053e4f4c6fa78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b0053e4f4c6fa78)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b0053e4f4c6fa78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b0053e4f4c6fa78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b0053e4f4c6fa78)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b0053e4f4c6fa78)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b0053e4f4c6fa78)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b0053e4f4c6fa78)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b0053e4f4c6fa78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b0053e4f4c6fa78)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b0053e4f4c6fa78)]
    fn rust_7b0053e4f4c6fa78(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b0053e4f4c6fa78"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b0053e4f4c6fa78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B0053E4F4C6FA78,
        GROUP_NAME,
        "count_rust_ljava_nio_a_za_7b0053e4f4c6fa78"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b0053e4f4c6fa78)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b0053e4f4c6fa78)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b0053e4f4c6fa78)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b0053e4f4c6fa78)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b0053e4f4c6fa78)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b0053e4f4c6fa78)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b0053e4f4c6fa78)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b0053e4f4c6fa78)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b0053e4f4c6fa78)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b0053e4f4c6fa78)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b0053e4f4c6fa78)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b0053e4f4c6fa78)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b0053e4f4c6fa78)]
    fn reference_7b0053e4f4c6fa78(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b0053e4f4c6fa78"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7cce60fb349e3e1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7CCE60FB349E3E1F,
        GROUP_NAME,
        "count_rust_a_za_z_7cce60fb349e3e1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7cce60fb349e3e1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7cce60fb349e3e1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7cce60fb349e3e1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7cce60fb349e3e1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7cce60fb349e3e1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7cce60fb349e3e1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7cce60fb349e3e1f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7cce60fb349e3e1f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7cce60fb349e3e1f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7cce60fb349e3e1f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7cce60fb349e3e1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7cce60fb349e3e1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7cce60fb349e3e1f)]
    fn rust_7cce60fb349e3e1f(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7cce60fb349e3e1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7cce60fb349e3e1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7CCE60FB349E3E1F,
        GROUP_NAME,
        "count_rust_a_za_z_7cce60fb349e3e1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7cce60fb349e3e1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7cce60fb349e3e1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7cce60fb349e3e1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7cce60fb349e3e1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7cce60fb349e3e1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7cce60fb349e3e1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7cce60fb349e3e1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7cce60fb349e3e1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7cce60fb349e3e1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7cce60fb349e3e1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7cce60fb349e3e1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7cce60fb349e3e1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7cce60fb349e3e1f)]
    fn reference_7cce60fb349e3e1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7cce60fb349e3e1f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_705342d3050107f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_705342D3050107F8,
        GROUP_NAME,
        "count_rust_a_z0_9_1_705342d3050107f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_705342d3050107f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_705342d3050107f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_705342d3050107f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_705342d3050107f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_705342d3050107f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_705342d3050107f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_705342d3050107f8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_705342d3050107f8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_705342d3050107f8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_705342d3050107f8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_705342d3050107f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_705342d3050107f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_705342d3050107f8)]
    fn rust_705342d3050107f8(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_705342d3050107f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_705342d3050107f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_705342D3050107F8,
        GROUP_NAME,
        "count_rust_a_z0_9_1_705342d3050107f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_705342d3050107f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_705342d3050107f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_705342d3050107f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_705342d3050107f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_705342d3050107f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_705342d3050107f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_705342d3050107f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_705342d3050107f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_705342d3050107f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_705342d3050107f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_705342d3050107f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_705342d3050107f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_705342d3050107f8)]
    fn reference_705342d3050107f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_705342d3050107f8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_909ec3804a563441(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_909EC3804A563441,
        GROUP_NAME,
        "count_rust_dn_0_9_a_909ec3804a563441"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_909ec3804a563441)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_909ec3804a563441)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_909ec3804a563441)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_909ec3804a563441)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_909ec3804a563441)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_909ec3804a563441)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_909ec3804a563441)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_909ec3804a563441)]
    #[bench::space_run(args = (8usize), setup = setup_rust_909ec3804a563441)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_909ec3804a563441)]
    #[bench::alternating(args = (10usize), setup = setup_rust_909ec3804a563441)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_909ec3804a563441)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_909ec3804a563441)]
    fn rust_909ec3804a563441(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_909ec3804a563441"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_909ec3804a563441(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_909EC3804A563441,
        GROUP_NAME,
        "count_rust_dn_0_9_a_909ec3804a563441"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_909ec3804a563441)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_909ec3804a563441)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_909ec3804a563441)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_909ec3804a563441)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_909ec3804a563441)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_909ec3804a563441)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_909ec3804a563441)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_909ec3804a563441)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_909ec3804a563441)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_909ec3804a563441)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_909ec3804a563441)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_909ec3804a563441)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_909ec3804a563441)]
    fn reference_909ec3804a563441(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_909ec3804a563441"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ff9fabc255b9512(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1FF9FABC255B9512,
        GROUP_NAME,
        "count_rust_info_a_za_z0_1ff9fabc255b9512"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ff9fabc255b9512)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ff9fabc255b9512)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ff9fabc255b9512)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ff9fabc255b9512)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ff9fabc255b9512)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ff9fabc255b9512)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ff9fabc255b9512)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ff9fabc255b9512)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ff9fabc255b9512)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ff9fabc255b9512)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ff9fabc255b9512)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ff9fabc255b9512)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ff9fabc255b9512)]
    fn rust_1ff9fabc255b9512(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ff9fabc255b9512"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ff9fabc255b9512(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1FF9FABC255B9512,
        GROUP_NAME,
        "count_rust_info_a_za_z0_1ff9fabc255b9512"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ff9fabc255b9512)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ff9fabc255b9512)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ff9fabc255b9512)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ff9fabc255b9512)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ff9fabc255b9512)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ff9fabc255b9512)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ff9fabc255b9512)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ff9fabc255b9512)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ff9fabc255b9512)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ff9fabc255b9512)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ff9fabc255b9512)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ff9fabc255b9512)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ff9fabc255b9512)]
    fn reference_1ff9fabc255b9512(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ff9fabc255b9512"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9aff1ba452a6826a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9AFF1BA452A6826A,
        GROUP_NAME,
        "count_rust_pattern_9aff1ba452a6826a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9aff1ba452a6826a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9aff1ba452a6826a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9aff1ba452a6826a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9aff1ba452a6826a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9aff1ba452a6826a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9aff1ba452a6826a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9aff1ba452a6826a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9aff1ba452a6826a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9aff1ba452a6826a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9aff1ba452a6826a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9aff1ba452a6826a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9aff1ba452a6826a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9aff1ba452a6826a)]
    fn rust_9aff1ba452a6826a(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9aff1ba452a6826a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9aff1ba452a6826a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9AFF1BA452A6826A,
        GROUP_NAME,
        "count_rust_pattern_9aff1ba452a6826a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9aff1ba452a6826a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9aff1ba452a6826a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9aff1ba452a6826a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9aff1ba452a6826a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9aff1ba452a6826a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9aff1ba452a6826a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9aff1ba452a6826a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9aff1ba452a6826a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9aff1ba452a6826a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9aff1ba452a6826a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9aff1ba452a6826a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9aff1ba452a6826a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9aff1ba452a6826a)]
    fn reference_9aff1ba452a6826a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9aff1ba452a6826a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9bf6b65f79f3dbb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9BF6B65F79F3DBB3,
        GROUP_NAME,
        "count_rust_a_f0_9_4_9bf6b65f79f3dbb3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9bf6b65f79f3dbb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9bf6b65f79f3dbb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9bf6b65f79f3dbb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9bf6b65f79f3dbb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9bf6b65f79f3dbb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9bf6b65f79f3dbb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9bf6b65f79f3dbb3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9bf6b65f79f3dbb3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9bf6b65f79f3dbb3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9bf6b65f79f3dbb3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9bf6b65f79f3dbb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9bf6b65f79f3dbb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9bf6b65f79f3dbb3)]
    fn rust_9bf6b65f79f3dbb3(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9bf6b65f79f3dbb3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9bf6b65f79f3dbb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9BF6B65F79F3DBB3,
        GROUP_NAME,
        "count_rust_a_f0_9_4_9bf6b65f79f3dbb3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9bf6b65f79f3dbb3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9bf6b65f79f3dbb3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9bf6b65f79f3dbb3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9bf6b65f79f3dbb3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9bf6b65f79f3dbb3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9bf6b65f79f3dbb3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9bf6b65f79f3dbb3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9bf6b65f79f3dbb3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9bf6b65f79f3dbb3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9bf6b65f79f3dbb3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9bf6b65f79f3dbb3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9bf6b65f79f3dbb3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9bf6b65f79f3dbb3)]
    fn reference_9bf6b65f79f3dbb3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9bf6b65f79f3dbb3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8f9d54f141786fbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8F9D54F141786FBE,
        GROUP_NAME,
        "count_rust_spiffe_a_z0_9_8f9d54f141786fbe"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8f9d54f141786fbe)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8f9d54f141786fbe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8f9d54f141786fbe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8f9d54f141786fbe)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8f9d54f141786fbe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8f9d54f141786fbe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8f9d54f141786fbe)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8f9d54f141786fbe)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8f9d54f141786fbe)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8f9d54f141786fbe)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8f9d54f141786fbe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8f9d54f141786fbe)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8f9d54f141786fbe)]
    fn rust_8f9d54f141786fbe(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8f9d54f141786fbe"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f9d54f141786fbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F9D54F141786FBE,
        GROUP_NAME,
        "count_rust_spiffe_a_z0_9_8f9d54f141786fbe"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f9d54f141786fbe)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f9d54f141786fbe)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f9d54f141786fbe)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f9d54f141786fbe)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f9d54f141786fbe)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f9d54f141786fbe)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f9d54f141786fbe)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f9d54f141786fbe)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f9d54f141786fbe)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f9d54f141786fbe)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f9d54f141786fbe)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f9d54f141786fbe)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f9d54f141786fbe)]
    fn reference_8f9d54f141786fbe(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f9d54f141786fbe"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d06b817239d654b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D06B817239D654B,
        GROUP_NAME,
        "count_rust_claim_a_z_7d06b817239d654b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d06b817239d654b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d06b817239d654b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d06b817239d654b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d06b817239d654b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d06b817239d654b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d06b817239d654b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d06b817239d654b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d06b817239d654b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d06b817239d654b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d06b817239d654b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d06b817239d654b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d06b817239d654b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d06b817239d654b)]
    fn rust_7d06b817239d654b(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d06b817239d654b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d06b817239d654b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D06B817239D654B,
        GROUP_NAME,
        "count_rust_claim_a_z_7d06b817239d654b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d06b817239d654b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d06b817239d654b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d06b817239d654b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d06b817239d654b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d06b817239d654b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d06b817239d654b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d06b817239d654b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d06b817239d654b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d06b817239d654b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d06b817239d654b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d06b817239d654b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d06b817239d654b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d06b817239d654b)]
    fn reference_7d06b817239d654b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d06b817239d654b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f352e36b602558cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F352E36B602558CF,
        GROUP_NAME,
        "count_rust_a_za_z_properties_f352e36b602558cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f352e36b602558cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f352e36b602558cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f352e36b602558cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f352e36b602558cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f352e36b602558cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f352e36b602558cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f352e36b602558cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f352e36b602558cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f352e36b602558cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f352e36b602558cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f352e36b602558cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f352e36b602558cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f352e36b602558cf)]
    fn rust_f352e36b602558cf(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f352e36b602558cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f352e36b602558cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F352E36B602558CF,
        GROUP_NAME,
        "count_rust_a_za_z_properties_f352e36b602558cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f352e36b602558cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f352e36b602558cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f352e36b602558cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f352e36b602558cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f352e36b602558cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f352e36b602558cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f352e36b602558cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f352e36b602558cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f352e36b602558cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f352e36b602558cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f352e36b602558cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f352e36b602558cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f352e36b602558cf)]
    fn reference_f352e36b602558cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f352e36b602558cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0f93621d3386c6b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0F93621D3386C6B9,
        GROUP_NAME,
        "count_rust_a_za_z0_9_0f93621d3386c6b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0f93621d3386c6b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0f93621d3386c6b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0f93621d3386c6b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0f93621d3386c6b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0f93621d3386c6b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0f93621d3386c6b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0f93621d3386c6b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0f93621d3386c6b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0f93621d3386c6b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0f93621d3386c6b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0f93621d3386c6b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0f93621d3386c6b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0f93621d3386c6b9)]
    fn rust_0f93621d3386c6b9(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0f93621d3386c6b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f93621d3386c6b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F93621D3386C6B9,
        GROUP_NAME,
        "count_rust_a_za_z0_9_0f93621d3386c6b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f93621d3386c6b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f93621d3386c6b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f93621d3386c6b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f93621d3386c6b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f93621d3386c6b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f93621d3386c6b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f93621d3386c6b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f93621d3386c6b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f93621d3386c6b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f93621d3386c6b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f93621d3386c6b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f93621d3386c6b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f93621d3386c6b9)]
    fn reference_0f93621d3386c6b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f93621d3386c6b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1d9a6c3e41582cb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1D9A6C3E41582CB0,
        GROUP_NAME,
        "count_rust_x23_x5b_x5d_x7e_1d9a6c3e41582cb0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1d9a6c3e41582cb0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1d9a6c3e41582cb0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1d9a6c3e41582cb0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1d9a6c3e41582cb0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1d9a6c3e41582cb0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1d9a6c3e41582cb0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1d9a6c3e41582cb0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1d9a6c3e41582cb0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1d9a6c3e41582cb0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1d9a6c3e41582cb0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1d9a6c3e41582cb0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1d9a6c3e41582cb0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1d9a6c3e41582cb0)]
    fn rust_1d9a6c3e41582cb0(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1d9a6c3e41582cb0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d9a6c3e41582cb0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D9A6C3E41582CB0,
        GROUP_NAME,
        "count_rust_x23_x5b_x5d_x7e_1d9a6c3e41582cb0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d9a6c3e41582cb0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d9a6c3e41582cb0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d9a6c3e41582cb0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d9a6c3e41582cb0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d9a6c3e41582cb0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d9a6c3e41582cb0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d9a6c3e41582cb0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d9a6c3e41582cb0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d9a6c3e41582cb0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d9a6c3e41582cb0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d9a6c3e41582cb0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d9a6c3e41582cb0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d9a6c3e41582cb0)]
    fn reference_1d9a6c3e41582cb0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d9a6c3e41582cb0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26326666b6c87537(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_26326666B6C87537, GROUP_NAME, "count_rust_a_z_26326666b6c87537")]
    #[bench::empty(args = (0usize), setup = setup_rust_26326666b6c87537)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26326666b6c87537)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26326666b6c87537)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26326666b6c87537)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26326666b6c87537)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26326666b6c87537)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26326666b6c87537)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26326666b6c87537)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26326666b6c87537)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26326666b6c87537)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26326666b6c87537)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26326666b6c87537)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26326666b6c87537)]
    fn rust_26326666b6c87537(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26326666b6c87537"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26326666b6c87537(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26326666B6C87537,
        GROUP_NAME,
        "count_rust_a_z_26326666b6c87537"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26326666b6c87537)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26326666b6c87537)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26326666b6c87537)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26326666b6c87537)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26326666b6c87537)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26326666b6c87537)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26326666b6c87537)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26326666b6c87537)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26326666b6c87537)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26326666b6c87537)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26326666b6c87537)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26326666b6c87537)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26326666b6c87537)]
    fn reference_26326666b6c87537(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26326666b6c87537"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4cae9b65b13f8fdd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4CAE9B65B13F8FDD,
        GROUP_NAME,
        "count_rust_a_za_z0_9_4cae9b65b13f8fdd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4cae9b65b13f8fdd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4cae9b65b13f8fdd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4cae9b65b13f8fdd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4cae9b65b13f8fdd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4cae9b65b13f8fdd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4cae9b65b13f8fdd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4cae9b65b13f8fdd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4cae9b65b13f8fdd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4cae9b65b13f8fdd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4cae9b65b13f8fdd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4cae9b65b13f8fdd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4cae9b65b13f8fdd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4cae9b65b13f8fdd)]
    fn rust_4cae9b65b13f8fdd(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4cae9b65b13f8fdd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4cae9b65b13f8fdd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4CAE9B65B13F8FDD,
        GROUP_NAME,
        "count_rust_a_za_z0_9_4cae9b65b13f8fdd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4cae9b65b13f8fdd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4cae9b65b13f8fdd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4cae9b65b13f8fdd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4cae9b65b13f8fdd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4cae9b65b13f8fdd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4cae9b65b13f8fdd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4cae9b65b13f8fdd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4cae9b65b13f8fdd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4cae9b65b13f8fdd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4cae9b65b13f8fdd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4cae9b65b13f8fdd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4cae9b65b13f8fdd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4cae9b65b13f8fdd)]
    fn reference_4cae9b65b13f8fdd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4cae9b65b13f8fdd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8381e517e54c8542(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8381E517E54C8542,
        GROUP_NAME,
        "count_rust_a_za_z0_9_8381e517e54c8542"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8381e517e54c8542)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8381e517e54c8542)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8381e517e54c8542)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8381e517e54c8542)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8381e517e54c8542)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8381e517e54c8542)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8381e517e54c8542)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8381e517e54c8542)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8381e517e54c8542)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8381e517e54c8542)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8381e517e54c8542)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8381e517e54c8542)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8381e517e54c8542)]
    fn rust_8381e517e54c8542(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8381e517e54c8542"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8381e517e54c8542(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8381E517E54C8542,
        GROUP_NAME,
        "count_rust_a_za_z0_9_8381e517e54c8542"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8381e517e54c8542)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8381e517e54c8542)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8381e517e54c8542)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8381e517e54c8542)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8381e517e54c8542)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8381e517e54c8542)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8381e517e54c8542)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8381e517e54c8542)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8381e517e54c8542)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8381e517e54c8542)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8381e517e54c8542)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8381e517e54c8542)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8381e517e54c8542)]
    fn reference_8381e517e54c8542(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8381e517e54c8542"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_95b7688bffa779f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_95B7688BFFA779F4,
        GROUP_NAME,
        "count_rust_a_za_z0_9_95b7688bffa779f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_95b7688bffa779f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_95b7688bffa779f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_95b7688bffa779f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_95b7688bffa779f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_95b7688bffa779f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_95b7688bffa779f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_95b7688bffa779f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_95b7688bffa779f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_95b7688bffa779f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_95b7688bffa779f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_95b7688bffa779f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_95b7688bffa779f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_95b7688bffa779f4)]
    fn rust_95b7688bffa779f4(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_95b7688bffa779f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95b7688bffa779f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95B7688BFFA779F4,
        GROUP_NAME,
        "count_rust_a_za_z0_9_95b7688bffa779f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95b7688bffa779f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95b7688bffa779f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95b7688bffa779f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95b7688bffa779f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95b7688bffa779f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95b7688bffa779f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95b7688bffa779f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95b7688bffa779f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95b7688bffa779f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95b7688bffa779f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95b7688bffa779f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95b7688bffa779f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95b7688bffa779f4)]
    fn reference_95b7688bffa779f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95b7688bffa779f4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_981db3bef13f2df4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_981DB3BEF13F2DF4,
        GROUP_NAME,
        "count_rust_a_za_z0_9_981db3bef13f2df4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_981db3bef13f2df4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_981db3bef13f2df4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_981db3bef13f2df4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_981db3bef13f2df4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_981db3bef13f2df4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_981db3bef13f2df4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_981db3bef13f2df4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_981db3bef13f2df4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_981db3bef13f2df4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_981db3bef13f2df4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_981db3bef13f2df4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_981db3bef13f2df4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_981db3bef13f2df4)]
    fn rust_981db3bef13f2df4(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_981db3bef13f2df4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_981db3bef13f2df4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_981DB3BEF13F2DF4,
        GROUP_NAME,
        "count_rust_a_za_z0_9_981db3bef13f2df4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_981db3bef13f2df4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_981db3bef13f2df4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_981db3bef13f2df4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_981db3bef13f2df4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_981db3bef13f2df4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_981db3bef13f2df4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_981db3bef13f2df4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_981db3bef13f2df4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_981db3bef13f2df4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_981db3bef13f2df4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_981db3bef13f2df4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_981db3bef13f2df4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_981db3bef13f2df4)]
    fn reference_981db3bef13f2df4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_981db3bef13f2df4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b527f14dbd7ec574(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B527F14DBD7EC574,
        GROUP_NAME,
        "count_rust_a_za_z0_9_b527f14dbd7ec574"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b527f14dbd7ec574)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b527f14dbd7ec574)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b527f14dbd7ec574)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b527f14dbd7ec574)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b527f14dbd7ec574)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b527f14dbd7ec574)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b527f14dbd7ec574)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b527f14dbd7ec574)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b527f14dbd7ec574)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b527f14dbd7ec574)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b527f14dbd7ec574)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b527f14dbd7ec574)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b527f14dbd7ec574)]
    fn rust_b527f14dbd7ec574(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b527f14dbd7ec574"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b527f14dbd7ec574(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B527F14DBD7EC574,
        GROUP_NAME,
        "count_rust_a_za_z0_9_b527f14dbd7ec574"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b527f14dbd7ec574)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b527f14dbd7ec574)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b527f14dbd7ec574)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b527f14dbd7ec574)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b527f14dbd7ec574)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b527f14dbd7ec574)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b527f14dbd7ec574)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b527f14dbd7ec574)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b527f14dbd7ec574)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b527f14dbd7ec574)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b527f14dbd7ec574)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b527f14dbd7ec574)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b527f14dbd7ec574)]
    fn reference_b527f14dbd7ec574(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b527f14dbd7ec574"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c126de9cf2a251d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C126DE9CF2A251D1,
        GROUP_NAME,
        "count_rust_a_z0_9_c126de9cf2a251d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c126de9cf2a251d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c126de9cf2a251d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c126de9cf2a251d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c126de9cf2a251d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c126de9cf2a251d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c126de9cf2a251d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c126de9cf2a251d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c126de9cf2a251d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c126de9cf2a251d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c126de9cf2a251d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c126de9cf2a251d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c126de9cf2a251d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c126de9cf2a251d1)]
    fn rust_c126de9cf2a251d1(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c126de9cf2a251d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c126de9cf2a251d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C126DE9CF2A251D1,
        GROUP_NAME,
        "count_rust_a_z0_9_c126de9cf2a251d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c126de9cf2a251d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c126de9cf2a251d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c126de9cf2a251d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c126de9cf2a251d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c126de9cf2a251d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c126de9cf2a251d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c126de9cf2a251d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c126de9cf2a251d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c126de9cf2a251d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c126de9cf2a251d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c126de9cf2a251d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c126de9cf2a251d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c126de9cf2a251d1)]
    fn reference_c126de9cf2a251d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c126de9cf2a251d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ccdee5f2f0049cdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CCDEE5F2F0049CDB,
        GROUP_NAME,
        "count_rust_pattern_ccdee5f2f0049cdb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ccdee5f2f0049cdb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ccdee5f2f0049cdb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ccdee5f2f0049cdb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ccdee5f2f0049cdb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ccdee5f2f0049cdb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ccdee5f2f0049cdb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ccdee5f2f0049cdb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ccdee5f2f0049cdb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ccdee5f2f0049cdb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ccdee5f2f0049cdb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ccdee5f2f0049cdb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ccdee5f2f0049cdb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ccdee5f2f0049cdb)]
    fn rust_ccdee5f2f0049cdb(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ccdee5f2f0049cdb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ccdee5f2f0049cdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CCDEE5F2F0049CDB,
        GROUP_NAME,
        "count_rust_pattern_ccdee5f2f0049cdb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ccdee5f2f0049cdb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ccdee5f2f0049cdb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ccdee5f2f0049cdb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ccdee5f2f0049cdb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ccdee5f2f0049cdb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ccdee5f2f0049cdb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ccdee5f2f0049cdb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ccdee5f2f0049cdb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ccdee5f2f0049cdb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ccdee5f2f0049cdb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ccdee5f2f0049cdb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ccdee5f2f0049cdb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ccdee5f2f0049cdb)]
    fn reference_ccdee5f2f0049cdb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ccdee5f2f0049cdb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d170c4925835a801(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D170C4925835A801, GROUP_NAME, "count_rust_a_z_d170c4925835a801")]
    #[bench::empty(args = (0usize), setup = setup_rust_d170c4925835a801)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d170c4925835a801)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d170c4925835a801)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d170c4925835a801)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d170c4925835a801)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d170c4925835a801)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d170c4925835a801)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d170c4925835a801)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d170c4925835a801)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d170c4925835a801)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d170c4925835a801)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d170c4925835a801)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d170c4925835a801)]
    fn rust_d170c4925835a801(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d170c4925835a801"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d170c4925835a801(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D170C4925835A801,
        GROUP_NAME,
        "count_rust_a_z_d170c4925835a801"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d170c4925835a801)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d170c4925835a801)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d170c4925835a801)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d170c4925835a801)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d170c4925835a801)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d170c4925835a801)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d170c4925835a801)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d170c4925835a801)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d170c4925835a801)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d170c4925835a801)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d170c4925835a801)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d170c4925835a801)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d170c4925835a801)]
    fn reference_d170c4925835a801(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d170c4925835a801"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db14c1ae1c31dce8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DB14C1AE1C31DCE8,
        GROUP_NAME,
        "count_rust_a_za_z0_9_db14c1ae1c31dce8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_db14c1ae1c31dce8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db14c1ae1c31dce8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db14c1ae1c31dce8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db14c1ae1c31dce8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db14c1ae1c31dce8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db14c1ae1c31dce8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db14c1ae1c31dce8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db14c1ae1c31dce8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db14c1ae1c31dce8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db14c1ae1c31dce8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db14c1ae1c31dce8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db14c1ae1c31dce8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db14c1ae1c31dce8)]
    fn rust_db14c1ae1c31dce8(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db14c1ae1c31dce8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db14c1ae1c31dce8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB14C1AE1C31DCE8,
        GROUP_NAME,
        "count_rust_a_za_z0_9_db14c1ae1c31dce8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db14c1ae1c31dce8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db14c1ae1c31dce8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db14c1ae1c31dce8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db14c1ae1c31dce8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db14c1ae1c31dce8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db14c1ae1c31dce8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db14c1ae1c31dce8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db14c1ae1c31dce8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db14c1ae1c31dce8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db14c1ae1c31dce8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db14c1ae1c31dce8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db14c1ae1c31dce8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db14c1ae1c31dce8)]
    fn reference_db14c1ae1c31dce8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db14c1ae1c31dce8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dbffabe84167c631(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DBFFABE84167C631,
        GROUP_NAME,
        "count_rust_a_za_z0_9_dbffabe84167c631"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dbffabe84167c631)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dbffabe84167c631)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dbffabe84167c631)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dbffabe84167c631)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dbffabe84167c631)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dbffabe84167c631)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dbffabe84167c631)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dbffabe84167c631)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dbffabe84167c631)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dbffabe84167c631)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dbffabe84167c631)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dbffabe84167c631)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dbffabe84167c631)]
    fn rust_dbffabe84167c631(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dbffabe84167c631"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dbffabe84167c631(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DBFFABE84167C631,
        GROUP_NAME,
        "count_rust_a_za_z0_9_dbffabe84167c631"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dbffabe84167c631)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dbffabe84167c631)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dbffabe84167c631)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dbffabe84167c631)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dbffabe84167c631)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dbffabe84167c631)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dbffabe84167c631)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dbffabe84167c631)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dbffabe84167c631)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dbffabe84167c631)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dbffabe84167c631)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dbffabe84167c631)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dbffabe84167c631)]
    fn reference_dbffabe84167c631(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dbffabe84167c631"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e713d1125f62cc65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E713D1125F62CC65,
        GROUP_NAME,
        "count_rust_a_za_z0_9_e713d1125f62cc65"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e713d1125f62cc65)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e713d1125f62cc65)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e713d1125f62cc65)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e713d1125f62cc65)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e713d1125f62cc65)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e713d1125f62cc65)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e713d1125f62cc65)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e713d1125f62cc65)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e713d1125f62cc65)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e713d1125f62cc65)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e713d1125f62cc65)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e713d1125f62cc65)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e713d1125f62cc65)]
    fn rust_e713d1125f62cc65(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e713d1125f62cc65"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e713d1125f62cc65(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E713D1125F62CC65,
        GROUP_NAME,
        "count_rust_a_za_z0_9_e713d1125f62cc65"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e713d1125f62cc65)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e713d1125f62cc65)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e713d1125f62cc65)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e713d1125f62cc65)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e713d1125f62cc65)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e713d1125f62cc65)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e713d1125f62cc65)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e713d1125f62cc65)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e713d1125f62cc65)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e713d1125f62cc65)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e713d1125f62cc65)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e713d1125f62cc65)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e713d1125f62cc65)]
    fn reference_e713d1125f62cc65(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e713d1125f62cc65"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e99dc10f0e489653(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E99DC10F0E489653, GROUP_NAME, "count_rust_a_z_2_e99dc10f0e489653")]
    #[bench::empty(args = (0usize), setup = setup_rust_e99dc10f0e489653)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e99dc10f0e489653)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e99dc10f0e489653)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e99dc10f0e489653)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e99dc10f0e489653)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e99dc10f0e489653)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e99dc10f0e489653)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e99dc10f0e489653)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e99dc10f0e489653)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e99dc10f0e489653)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e99dc10f0e489653)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e99dc10f0e489653)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e99dc10f0e489653)]
    fn rust_e99dc10f0e489653(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e99dc10f0e489653"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e99dc10f0e489653(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E99DC10F0E489653,
        GROUP_NAME,
        "count_rust_a_z_2_e99dc10f0e489653"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e99dc10f0e489653)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e99dc10f0e489653)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e99dc10f0e489653)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e99dc10f0e489653)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e99dc10f0e489653)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e99dc10f0e489653)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e99dc10f0e489653)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e99dc10f0e489653)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e99dc10f0e489653)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e99dc10f0e489653)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e99dc10f0e489653)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e99dc10f0e489653)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e99dc10f0e489653)]
    fn reference_e99dc10f0e489653(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e99dc10f0e489653"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ecd1df8c3c9727a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ECD1DF8C3C9727A1,
        GROUP_NAME,
        "count_rust_pattern_ecd1df8c3c9727a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ecd1df8c3c9727a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ecd1df8c3c9727a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ecd1df8c3c9727a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ecd1df8c3c9727a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ecd1df8c3c9727a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ecd1df8c3c9727a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ecd1df8c3c9727a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ecd1df8c3c9727a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ecd1df8c3c9727a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ecd1df8c3c9727a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ecd1df8c3c9727a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ecd1df8c3c9727a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ecd1df8c3c9727a1)]
    fn rust_ecd1df8c3c9727a1(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ecd1df8c3c9727a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ecd1df8c3c9727a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ECD1DF8C3C9727A1,
        GROUP_NAME,
        "count_rust_pattern_ecd1df8c3c9727a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ecd1df8c3c9727a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ecd1df8c3c9727a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ecd1df8c3c9727a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ecd1df8c3c9727a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ecd1df8c3c9727a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ecd1df8c3c9727a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ecd1df8c3c9727a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ecd1df8c3c9727a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ecd1df8c3c9727a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ecd1df8c3c9727a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ecd1df8c3c9727a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ecd1df8c3c9727a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ecd1df8c3c9727a1)]
    fn reference_ecd1df8c3c9727a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ecd1df8c3c9727a1"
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
                criterion::BenchmarkId::new(RUST_6B3533E0EF2A7D39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6b3533e0ef2a7d39(regime);
                    bencher.iter(|| rust_6b3533e0ef2a7d39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6B3533E0EF2A7D39.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6b3533e0ef2a7d39(regime);
                    bencher.iter(|| reference_6b3533e0ef2a7d39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DBF965AE4D11A36D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dbf965ae4d11a36d(regime);
                    bencher.iter(|| rust_dbf965ae4d11a36d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DBF965AE4D11A36D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dbf965ae4d11a36d(regime);
                    bencher.iter(|| reference_dbf965ae4d11a36d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3E5B29D23117ED77.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3e5b29d23117ed77(regime);
                    bencher.iter(|| rust_3e5b29d23117ed77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E5B29D23117ED77.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e5b29d23117ed77(regime);
                    bencher.iter(|| reference_3e5b29d23117ed77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_57DF50429976F783.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_57df50429976f783(regime);
                    bencher.iter(|| rust_57df50429976f783(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57DF50429976F783.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57df50429976f783(regime);
                    bencher.iter(|| reference_57df50429976f783(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FD2656B9BE3B2DF9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fd2656b9be3b2df9(regime);
                    bencher.iter(|| rust_fd2656b9be3b2df9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FD2656B9BE3B2DF9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fd2656b9be3b2df9(regime);
                    bencher.iter(|| reference_fd2656b9be3b2df9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02AE79A798E171E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02ae79a798e171e7(regime);
                    bencher.iter(|| rust_02ae79a798e171e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02AE79A798E171E7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02ae79a798e171e7(regime);
                    bencher.iter(|| reference_02ae79a798e171e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B0053E4F4C6FA78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b0053e4f4c6fa78(regime);
                    bencher.iter(|| rust_7b0053e4f4c6fa78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B0053E4F4C6FA78.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b0053e4f4c6fa78(regime);
                    bencher.iter(|| reference_7b0053e4f4c6fa78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7CCE60FB349E3E1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7cce60fb349e3e1f(regime);
                    bencher.iter(|| rust_7cce60fb349e3e1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7CCE60FB349E3E1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7cce60fb349e3e1f(regime);
                    bencher.iter(|| reference_7cce60fb349e3e1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_705342D3050107F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_705342d3050107f8(regime);
                    bencher.iter(|| rust_705342d3050107f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_705342D3050107F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_705342d3050107f8(regime);
                    bencher.iter(|| reference_705342d3050107f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_909EC3804A563441.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_909ec3804a563441(regime);
                    bencher.iter(|| rust_909ec3804a563441(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_909EC3804A563441.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_909ec3804a563441(regime);
                    bencher.iter(|| reference_909ec3804a563441(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1FF9FABC255B9512.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ff9fabc255b9512(regime);
                    bencher.iter(|| rust_1ff9fabc255b9512(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1FF9FABC255B9512.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ff9fabc255b9512(regime);
                    bencher.iter(|| reference_1ff9fabc255b9512(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9AFF1BA452A6826A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9aff1ba452a6826a(regime);
                    bencher.iter(|| rust_9aff1ba452a6826a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9AFF1BA452A6826A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9aff1ba452a6826a(regime);
                    bencher.iter(|| reference_9aff1ba452a6826a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9BF6B65F79F3DBB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9bf6b65f79f3dbb3(regime);
                    bencher.iter(|| rust_9bf6b65f79f3dbb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9BF6B65F79F3DBB3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9bf6b65f79f3dbb3(regime);
                    bencher.iter(|| reference_9bf6b65f79f3dbb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8F9D54F141786FBE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8f9d54f141786fbe(regime);
                    bencher.iter(|| rust_8f9d54f141786fbe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F9D54F141786FBE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f9d54f141786fbe(regime);
                    bencher.iter(|| reference_8f9d54f141786fbe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D06B817239D654B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d06b817239d654b(regime);
                    bencher.iter(|| rust_7d06b817239d654b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D06B817239D654B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d06b817239d654b(regime);
                    bencher.iter(|| reference_7d06b817239d654b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F352E36B602558CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f352e36b602558cf(regime);
                    bencher.iter(|| rust_f352e36b602558cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F352E36B602558CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f352e36b602558cf(regime);
                    bencher.iter(|| reference_f352e36b602558cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0F93621D3386C6B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0f93621d3386c6b9(regime);
                    bencher.iter(|| rust_0f93621d3386c6b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F93621D3386C6B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f93621d3386c6b9(regime);
                    bencher.iter(|| reference_0f93621d3386c6b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1D9A6C3E41582CB0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1d9a6c3e41582cb0(regime);
                    bencher.iter(|| rust_1d9a6c3e41582cb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D9A6C3E41582CB0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d9a6c3e41582cb0(regime);
                    bencher.iter(|| reference_1d9a6c3e41582cb0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26326666B6C87537.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26326666b6c87537(regime);
                    bencher.iter(|| rust_26326666b6c87537(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26326666B6C87537.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26326666b6c87537(regime);
                    bencher.iter(|| reference_26326666b6c87537(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4CAE9B65B13F8FDD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4cae9b65b13f8fdd(regime);
                    bencher.iter(|| rust_4cae9b65b13f8fdd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4CAE9B65B13F8FDD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4cae9b65b13f8fdd(regime);
                    bencher.iter(|| reference_4cae9b65b13f8fdd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8381E517E54C8542.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8381e517e54c8542(regime);
                    bencher.iter(|| rust_8381e517e54c8542(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8381E517E54C8542.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8381e517e54c8542(regime);
                    bencher.iter(|| reference_8381e517e54c8542(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_95B7688BFFA779F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_95b7688bffa779f4(regime);
                    bencher.iter(|| rust_95b7688bffa779f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95B7688BFFA779F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95b7688bffa779f4(regime);
                    bencher.iter(|| reference_95b7688bffa779f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_981DB3BEF13F2DF4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_981db3bef13f2df4(regime);
                    bencher.iter(|| rust_981db3bef13f2df4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_981DB3BEF13F2DF4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_981db3bef13f2df4(regime);
                    bencher.iter(|| reference_981db3bef13f2df4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B527F14DBD7EC574.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b527f14dbd7ec574(regime);
                    bencher.iter(|| rust_b527f14dbd7ec574(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B527F14DBD7EC574.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b527f14dbd7ec574(regime);
                    bencher.iter(|| reference_b527f14dbd7ec574(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C126DE9CF2A251D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c126de9cf2a251d1(regime);
                    bencher.iter(|| rust_c126de9cf2a251d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C126DE9CF2A251D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c126de9cf2a251d1(regime);
                    bencher.iter(|| reference_c126de9cf2a251d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CCDEE5F2F0049CDB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ccdee5f2f0049cdb(regime);
                    bencher.iter(|| rust_ccdee5f2f0049cdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CCDEE5F2F0049CDB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ccdee5f2f0049cdb(regime);
                    bencher.iter(|| reference_ccdee5f2f0049cdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D170C4925835A801.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d170c4925835a801(regime);
                    bencher.iter(|| rust_d170c4925835a801(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D170C4925835A801.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d170c4925835a801(regime);
                    bencher.iter(|| reference_d170c4925835a801(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB14C1AE1C31DCE8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db14c1ae1c31dce8(regime);
                    bencher.iter(|| rust_db14c1ae1c31dce8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB14C1AE1C31DCE8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db14c1ae1c31dce8(regime);
                    bencher.iter(|| reference_db14c1ae1c31dce8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DBFFABE84167C631.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dbffabe84167c631(regime);
                    bencher.iter(|| rust_dbffabe84167c631(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DBFFABE84167C631.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dbffabe84167c631(regime);
                    bencher.iter(|| reference_dbffabe84167c631(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E713D1125F62CC65.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e713d1125f62cc65(regime);
                    bencher.iter(|| rust_e713d1125f62cc65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E713D1125F62CC65.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e713d1125f62cc65(regime);
                    bencher.iter(|| reference_e713d1125f62cc65(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E99DC10F0E489653.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e99dc10f0e489653(regime);
                    bencher.iter(|| rust_e99dc10f0e489653(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E99DC10F0E489653.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e99dc10f0e489653(regime);
                    bencher.iter(|| reference_e99dc10f0e489653(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ECD1DF8C3C9727A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ecd1df8c3c9727a1(regime);
                    bencher.iter(|| rust_ecd1df8c3c9727a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ECD1DF8C3C9727A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ecd1df8c3c9727a1(regime);
                    bencher.iter(|| reference_ecd1df8c3c9727a1(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_6B3533E0EF2A7D39 , REFERENCE_6B3533E0EF2A7D39 , RUST_DBF965AE4D11A36D , REFERENCE_DBF965AE4D11A36D , RUST_3E5B29D23117ED77 , REFERENCE_3E5B29D23117ED77 , RUST_57DF50429976F783 , REFERENCE_57DF50429976F783 , RUST_FD2656B9BE3B2DF9 , REFERENCE_FD2656B9BE3B2DF9 , RUST_02AE79A798E171E7 , REFERENCE_02AE79A798E171E7 , RUST_7B0053E4F4C6FA78 , REFERENCE_7B0053E4F4C6FA78 , RUST_7CCE60FB349E3E1F , REFERENCE_7CCE60FB349E3E1F , RUST_705342D3050107F8 , REFERENCE_705342D3050107F8 , RUST_909EC3804A563441 , REFERENCE_909EC3804A563441 , RUST_1FF9FABC255B9512 , REFERENCE_1FF9FABC255B9512 , RUST_9AFF1BA452A6826A , REFERENCE_9AFF1BA452A6826A , RUST_9BF6B65F79F3DBB3 , REFERENCE_9BF6B65F79F3DBB3 , RUST_8F9D54F141786FBE , REFERENCE_8F9D54F141786FBE , RUST_7D06B817239D654B , REFERENCE_7D06B817239D654B , RUST_F352E36B602558CF , REFERENCE_F352E36B602558CF , RUST_0F93621D3386C6B9 , REFERENCE_0F93621D3386C6B9 , RUST_1D9A6C3E41582CB0 , REFERENCE_1D9A6C3E41582CB0 , RUST_26326666B6C87537 , REFERENCE_26326666B6C87537 , RUST_4CAE9B65B13F8FDD , REFERENCE_4CAE9B65B13F8FDD , RUST_8381E517E54C8542 , REFERENCE_8381E517E54C8542 , RUST_95B7688BFFA779F4 , REFERENCE_95B7688BFFA779F4 , RUST_981DB3BEF13F2DF4 , REFERENCE_981DB3BEF13F2DF4 , RUST_B527F14DBD7EC574 , REFERENCE_B527F14DBD7EC574 , RUST_C126DE9CF2A251D1 , REFERENCE_C126DE9CF2A251D1 , RUST_CCDEE5F2F0049CDB , REFERENCE_CCDEE5F2F0049CDB , RUST_D170C4925835A801 , REFERENCE_D170C4925835A801 , RUST_DB14C1AE1C31DCE8 , REFERENCE_DB14C1AE1C31DCE8 , RUST_DBFFABE84167C631 , REFERENCE_DBFFABE84167C631 , RUST_E713D1125F62CC65 , REFERENCE_E713D1125F62CC65 , RUST_E99DC10F0E489653 , REFERENCE_E99DC10F0E489653 , RUST_ECD1DF8C3C9727A1 , REFERENCE_ECD1DF8C3C9727A1] , } , } ,);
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
