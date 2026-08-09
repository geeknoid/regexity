//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_repeat_unicode_anchored_003";
regexity::regex!(Native0, "^commons-cli:.*", dialect = Java);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^commons-cli:.*", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^\\\\\\\\.*", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^\\\\\\\\.*", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^org\\.codehaus\\.plexus:.*", dialect = Java);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^org\\.codehaus\\.plexus:.*", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^org\\.jline:.*", dialect = Java);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^org\\.jline:.*", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^org\\.slf4j:.*", dialect = Java);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^org\\.slf4j:.*", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^org\\.apache\\.maven\\.resolver:.*",
    dialect = Java
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^org\\.apache\\.maven\\.resolver:.*", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^org\\.apache\\.maven\\.wagon:.*", dialect = Java);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^org\\.apache\\.maven\\.wagon:.*", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^229 .* \\(\\|\\|\\|(\\d+)\\|\\)", dialect = Java);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^229 .* \\(\\|\\|\\|(\\d+)\\|\\)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^\\{[^{}]*}}", dialect = Java);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^\\{[^{}]*}}", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^PBEWith.*And.*", dialect = Java);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^PBEWith.*And.*", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^https?://[^/]+", dialect = Java);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^https?://[^/]+", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^do[^a-z].*", dialect = Java);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^do[^a-z].*", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\b[a-z]\\w*\\.", dialect = Java);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\b[a-z]\\w*\\.", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "\\bLOOKUP\\s+JOIN\\s+([\\w.*\\-]+)\\s+ON\\b",
    dialect = Java
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "\\bLOOKUP\\s+JOIN\\s+([\\w.*\\-]+)\\s+ON\\b",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, ".*?CassandraVersion=(.*?)$", dialect = Java);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, ".*?CassandraVersion=(.*?)$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, ".*[=:]$", dialect = Java);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, ".*[=:]$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, ".*[+-][0-9][0-9]$", dialect = Java);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, ".*[+-][0-9][0-9]$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, ".*\\$[0-9]*$", dialect = Java);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, ".*\\$[0-9]*$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "\\s*-XX:MaxDirectMemorySize\\s*=\\s*([0-9]+)\\s*([kKmMgG]?)\\s*$",
    dialect = Java
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "\\s*-XX:MaxDirectMemorySize\\s*=\\s*([0-9]+)\\s*([kKmMgG]?)\\s*$",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "/([^/]*[.][hH][tT][mM][lL]?)$", dialect = Java);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "/([^/]*[.][hH][tT][mM][lL]?)$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, " (\\d+)$", dialect = Java);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, " (\\d+)$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "\\{@(\\p{Alpha}+)\\b(.*?)}", dialect = Java);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "\\{@(\\p{Alpha}+)\\b(.*?)}", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "[+](.*?)(/)([0-9]+)(->)?$", dialect = Java);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "[+](.*?)(/)([0-9]+)(->)?$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "# from (.*)$", dialect = Java);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "# from (.*)$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "#(.*)$", dialect = Java);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "#(.*)$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "# by generator (.*)$", dialect = Java);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "# by generator (.*)$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "<\\w+\\s+\\w+\\s*=\\s*[\"']?.*[\"']?\\s*>.*$",
    dialect = Java
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "<\\w+\\s+\\w+\\s*=\\s*[\"']?.*[\"']?\\s*>.*$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "<\\w+\\s.*\\w+\\s*=\\s*[\"']?\\s*$",
    dialect = Java
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "<\\w+\\s.*\\w+\\s*=\\s*[\"']?\\s*$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "SRCFG\\d+: (.*)$", dialect = Java);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "SRCFG\\d+: (.*)$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, ":\\w{2,3}$", dialect = Java);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, ":\\w{2,3}$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\.[^.]*$", dialect = Java);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\.[^.]*$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\{\\{[^{}]*}$", dialect = Java);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\{\\{[^{}]*}$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12423usize,
        id: "1138fac980cd75bc",
        pattern: "^commons-cli:.*",
        engine: "Java Pattern",
        url: "https://github.com/apache/maven/blob/fc2cca364d269d77df24aea14ffcd92eba1105ad/src/graph/ReactorGraph.java",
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
        index: 11941usize,
        id: "324043c8f8976175",
        pattern: "^\\\\\\\\.*",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/FilePath.java",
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
        index: 12767usize,
        id: "43d9d35b58aac0c4",
        pattern: "^org\\.codehaus\\.plexus:.*",
        engine: "Java Pattern",
        url: "https://github.com/apache/maven/blob/fc2cca364d269d77df24aea14ffcd92eba1105ad/src/graph/ReactorGraph.java",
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
        index: 12768usize,
        id: "790a8363ea1aeb89",
        pattern: "^org\\.jline:.*",
        engine: "Java Pattern",
        url: "https://github.com/apache/maven/blob/fc2cca364d269d77df24aea14ffcd92eba1105ad/src/graph/ReactorGraph.java",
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
        index: 12769usize,
        id: "a8aefb749bfb3d76",
        pattern: "^org\\.slf4j:.*",
        engine: "Java Pattern",
        url: "https://github.com/apache/maven/blob/fc2cca364d269d77df24aea14ffcd92eba1105ad/src/graph/ReactorGraph.java",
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
        index: 12765usize,
        id: "bb2e0c5585a3ba74",
        pattern: "^org\\.apache\\.maven\\.resolver:.*",
        engine: "Java Pattern",
        url: "https://github.com/apache/maven/blob/fc2cca364d269d77df24aea14ffcd92eba1105ad/src/graph/ReactorGraph.java",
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
        index: 12766usize,
        id: "dfb8ed2782b9154e",
        pattern: "^org\\.apache\\.maven\\.wagon:.*",
        engine: "Java Pattern",
        url: "https://github.com/apache/maven/blob/fc2cca364d269d77df24aea14ffcd92eba1105ad/src/graph/ReactorGraph.java",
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
        index: 10521usize,
        id: "dafd0256a3162903",
        pattern: "^229 .* \\(\\|\\|\\|(\\d+)\\|\\)",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.base/share/classes/sun/net/ftp/impl/FtpClient.java",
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
        index: 12325usize,
        id: "2bda74e4c45e6ea8",
        pattern: "^\\{[^{}]*}}",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/misc/theme-verifier/src/main/java/org/keycloak/themeverifier/VerifyMessageProperties.java",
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
        index: 10815usize,
        id: "41fec94c31829833",
        pattern: "^PBEWith.*And.*",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.base/share/classes/sun/security/util/Pem.java",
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
        index: 12641usize,
        id: "3551bbf5c95970e1",
        pattern: "^https?://[^/]+",
        engine: "Java Pattern",
        url: "https://github.com/spring-projects/spring-framework/blob/b28569119fe7193adb4035d156b00b701c810a89/spring-web/src/main/java/org/springframework/http/client/observation/DefaultClientRequestObservationConvention.java",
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
        index: 12479usize,
        id: "22ca70b577b53212",
        pattern: "^do[^a-z].*",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/jenkins/security/stapler/DoActionFilter.java",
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
        index: 7839usize,
        id: "4e7bd1ba14510e66",
        pattern: "\\b[a-z]\\w*\\.",
        engine: "Kotlin Regex (Java Pattern)",
        url: "https://github.com/ktorio/ktor/blob/127a09a20267e49191405d2bc1e4abe3dd33d349/ktor-server/ktor-server-plugins/ktor-server-routing-openapi/common/src/io/ktor/server/routing/openapi/OpenApiRoutes.kt",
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
        index: 7784usize,
        id: "dab4ceb84bdf114a",
        pattern: "\\bLOOKUP\\s+JOIN\\s+([\\w.*\\-]+)\\s+ON\\b",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/esql/src/internalClusterTest/java/org/elasticsearch/xpack/esql/EsqlQueryDatasetResolver.java",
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
        index: 3451usize,
        id: "0df7426eb9210b57",
        pattern: ".*?CassandraVersion=(.*?)$",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/tools/stress/src/org/apache/cassandra/stress/settings/SettingsMisc.java",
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
        index: 3477usize,
        id: "e98f5f62e65edc08",
        pattern: ".*[=:]$",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.compiler/share/classes/com/sun/tools/javac/main/Option.java",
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
        index: 3474usize,
        id: "dd48c6a52235cea3",
        pattern: ".*[+-][0-9][0-9]$",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-table/flink-table-planner/src/main/java/org/apache/calcite/runtime/SqlFunctions.java",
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
        index: 3479usize,
        id: "e2e5cfe1882c575d",
        pattern: ".*\\$[0-9]*$",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/main/java/edu/umd/cs/findbugs/classfile/ClassDescriptor.java",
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
        index: 8224usize,
        id: "faad4a07d96b30a5",
        pattern: "\\s*-XX:MaxDirectMemorySize\\s*=\\s*([0-9]+)\\s*([kKmMgG]?)\\s*$",
        engine: "Java Pattern",
        url: "https://github.com/netty/netty/blob/b75f5fd44a6f5877dfcf5b74e74dfead995851ad/common/src/main/java/io/netty/util/internal/PlatformDependent.java",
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
        index: 3573usize,
        id: "e3363934234757ed",
        pattern: "/([^/]*[.][hH][tT][mM][lL]?)$",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/lang-impl/src/com/intellij/codeInsight/documentation/AbstractExternalFilter.java",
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
        index: 129usize,
        id: "eb7e3c4f27f05e8f",
        pattern: " (\\d+)$",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/main/java/edu/umd/cs/findbugs/detect/ViewCFG.java",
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
        index: 8479usize,
        id: "5e2fffa175b98f8f",
        pattern: "\\{@(\\p{Alpha}+)\\b(.*?)}",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/javadoc/utils/InlineTagUtil.java",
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
        index: 5414usize,
        id: "79a2cda6648957e3",
        pattern: "[+](.*?)(/)([0-9]+)(->)?$",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/libs/dissect/src/main/java/org/elasticsearch/dissect/DissectKey.java",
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
        index: 298usize,
        id: "8e09aa85eb0a6e8f",
        pattern: "# from (.*)$",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/python/python-psi-impl/src/com/jetbrains/python/sdk/skeleton/PySkeletonHeader.java",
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
        index: 313usize,
        id: "9e61a554ea944ee3",
        pattern: "#(.*)$",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/platform-api/src/com/intellij/ide/BrowserUtil.java",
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
        index: 296usize,
        id: "d00826d88ce9ad97",
        pattern: "# by generator (.*)$",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/python/python-psi-impl/src/com/jetbrains/python/sdk/skeleton/PySkeletonHeader.java",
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
        index: 4342usize,
        id: "e9b5a96468d9602f",
        pattern: "<\\w+\\s+\\w+\\s*=\\s*[\"']?.*[\"']?\\s*>.*$",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/java/java-impl/src/com/intellij/codeInspection/javaDoc/JavadocLinkAsPlainTextInspection.java",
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
        index: 4343usize,
        id: "827ea415694bab86",
        pattern: "<\\w+\\s.*\\w+\\s*=\\s*[\"']?\\s*$",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/java/java-impl/src/com/intellij/codeInspection/javaDoc/JavadocLinkAsPlainTextInspection.java",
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
        index: 5149usize,
        id: "c24808f876ef9b2e",
        pattern: "SRCFG\\d+: (.*)$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/quarkus/runtime/src/main/java/org/keycloak/quarkus/runtime/configuration/mappers/PropertyMapper.java",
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
        index: 3735usize,
        id: "a79b19cb771c29c1",
        pattern: ":\\w{2,3}$",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/jdk/src/classes/build/tools/cldrconverter/CLDRConverter.java",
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
        index: 6676usize,
        id: "a4936558a6415dd1",
        pattern: "\\.[^.]*$",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/OuterTypeFilenameCheck.java",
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
        index: 8526usize,
        id: "e2c6b70108076b1e",
        pattern: "\\{\\{[^{}]*}$",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/misc/theme-verifier/src/main/java/org/keycloak/themeverifier/VerifyMessageProperties.java",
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
    fn setup_native_1138fac980cd75bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1138FAC980CD75BC,
        GROUP_NAME,
        "count_java_commons_cli_1138fac980cd75bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1138fac980cd75bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1138fac980cd75bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1138fac980cd75bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1138fac980cd75bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1138fac980cd75bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1138fac980cd75bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1138fac980cd75bc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1138fac980cd75bc)]
    #[bench::space_run(args = (8usize), setup = setup_native_1138fac980cd75bc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1138fac980cd75bc)]
    #[bench::alternating(args = (10usize), setup = setup_native_1138fac980cd75bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1138fac980cd75bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1138fac980cd75bc)]
    fn native_1138fac980cd75bc(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1138fac980cd75bc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1138fac980cd75bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1138FAC980CD75BC,
        GROUP_NAME,
        "count_rust_commons_cli_1138fac980cd75bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1138fac980cd75bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1138fac980cd75bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1138fac980cd75bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1138fac980cd75bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1138fac980cd75bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1138fac980cd75bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1138fac980cd75bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1138fac980cd75bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1138fac980cd75bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1138fac980cd75bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1138fac980cd75bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1138fac980cd75bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1138fac980cd75bc)]
    fn rust_1138fac980cd75bc(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1138fac980cd75bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1138fac980cd75bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1138FAC980CD75BC,
        GROUP_NAME,
        "count_rust_commons_cli_1138fac980cd75bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1138fac980cd75bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1138fac980cd75bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1138fac980cd75bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1138fac980cd75bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1138fac980cd75bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1138fac980cd75bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1138fac980cd75bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1138fac980cd75bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1138fac980cd75bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1138fac980cd75bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1138fac980cd75bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1138fac980cd75bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1138fac980cd75bc)]
    fn reference_1138fac980cd75bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1138fac980cd75bc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_324043c8f8976175(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_324043C8F8976175,
        GROUP_NAME,
        "count_java_pattern_324043c8f8976175"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_324043c8f8976175)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_324043c8f8976175)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_324043c8f8976175)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_324043c8f8976175)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_324043c8f8976175)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_324043c8f8976175)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_324043c8f8976175)]
    #[bench::zero_run(args = (7usize), setup = setup_native_324043c8f8976175)]
    #[bench::space_run(args = (8usize), setup = setup_native_324043c8f8976175)]
    #[bench::newline_run(args = (9usize), setup = setup_native_324043c8f8976175)]
    #[bench::alternating(args = (10usize), setup = setup_native_324043c8f8976175)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_324043c8f8976175)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_324043c8f8976175)]
    fn native_324043c8f8976175(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_324043c8f8976175"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_324043c8f8976175(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_324043C8F8976175,
        GROUP_NAME,
        "count_rust_pattern_324043c8f8976175"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_324043c8f8976175)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_324043c8f8976175)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_324043c8f8976175)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_324043c8f8976175)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_324043c8f8976175)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_324043c8f8976175)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_324043c8f8976175)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_324043c8f8976175)]
    #[bench::space_run(args = (8usize), setup = setup_rust_324043c8f8976175)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_324043c8f8976175)]
    #[bench::alternating(args = (10usize), setup = setup_rust_324043c8f8976175)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_324043c8f8976175)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_324043c8f8976175)]
    fn rust_324043c8f8976175(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_324043c8f8976175"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_324043c8f8976175(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_324043C8F8976175,
        GROUP_NAME,
        "count_rust_pattern_324043c8f8976175"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_324043c8f8976175)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_324043c8f8976175)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_324043c8f8976175)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_324043c8f8976175)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_324043c8f8976175)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_324043c8f8976175)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_324043c8f8976175)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_324043c8f8976175)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_324043c8f8976175)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_324043c8f8976175)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_324043c8f8976175)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_324043c8f8976175)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_324043c8f8976175)]
    fn reference_324043c8f8976175(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_324043c8f8976175"
        );
        std::hint::black_box(result)
    }
    fn setup_native_43d9d35b58aac0c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_43D9D35B58AAC0C4,
        GROUP_NAME,
        "count_java_org_codehaus_plexus_43d9d35b58aac0c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_43d9d35b58aac0c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_43d9d35b58aac0c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_43d9d35b58aac0c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_43d9d35b58aac0c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_43d9d35b58aac0c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_43d9d35b58aac0c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_43d9d35b58aac0c4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_43d9d35b58aac0c4)]
    #[bench::space_run(args = (8usize), setup = setup_native_43d9d35b58aac0c4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_43d9d35b58aac0c4)]
    #[bench::alternating(args = (10usize), setup = setup_native_43d9d35b58aac0c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_43d9d35b58aac0c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_43d9d35b58aac0c4)]
    fn native_43d9d35b58aac0c4(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_43d9d35b58aac0c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_43d9d35b58aac0c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_43D9D35B58AAC0C4,
        GROUP_NAME,
        "count_rust_org_codehaus_plexus_43d9d35b58aac0c4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_43d9d35b58aac0c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43d9d35b58aac0c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43d9d35b58aac0c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43d9d35b58aac0c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43d9d35b58aac0c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43d9d35b58aac0c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43d9d35b58aac0c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43d9d35b58aac0c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43d9d35b58aac0c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43d9d35b58aac0c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43d9d35b58aac0c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43d9d35b58aac0c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43d9d35b58aac0c4)]
    fn rust_43d9d35b58aac0c4(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43d9d35b58aac0c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43d9d35b58aac0c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43D9D35B58AAC0C4,
        GROUP_NAME,
        "count_rust_org_codehaus_plexus_43d9d35b58aac0c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43d9d35b58aac0c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43d9d35b58aac0c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43d9d35b58aac0c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43d9d35b58aac0c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43d9d35b58aac0c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43d9d35b58aac0c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43d9d35b58aac0c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43d9d35b58aac0c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43d9d35b58aac0c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43d9d35b58aac0c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43d9d35b58aac0c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43d9d35b58aac0c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43d9d35b58aac0c4)]
    fn reference_43d9d35b58aac0c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43d9d35b58aac0c4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_790a8363ea1aeb89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_790A8363EA1AEB89,
        GROUP_NAME,
        "count_java_org_jline_790a8363ea1aeb89"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_790a8363ea1aeb89)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_790a8363ea1aeb89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_790a8363ea1aeb89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_790a8363ea1aeb89)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_790a8363ea1aeb89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_790a8363ea1aeb89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_790a8363ea1aeb89)]
    #[bench::zero_run(args = (7usize), setup = setup_native_790a8363ea1aeb89)]
    #[bench::space_run(args = (8usize), setup = setup_native_790a8363ea1aeb89)]
    #[bench::newline_run(args = (9usize), setup = setup_native_790a8363ea1aeb89)]
    #[bench::alternating(args = (10usize), setup = setup_native_790a8363ea1aeb89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_790a8363ea1aeb89)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_790a8363ea1aeb89)]
    fn native_790a8363ea1aeb89(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_790a8363ea1aeb89"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_790a8363ea1aeb89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_790A8363EA1AEB89,
        GROUP_NAME,
        "count_rust_org_jline_790a8363ea1aeb89"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_790a8363ea1aeb89)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_790a8363ea1aeb89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_790a8363ea1aeb89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_790a8363ea1aeb89)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_790a8363ea1aeb89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_790a8363ea1aeb89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_790a8363ea1aeb89)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_790a8363ea1aeb89)]
    #[bench::space_run(args = (8usize), setup = setup_rust_790a8363ea1aeb89)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_790a8363ea1aeb89)]
    #[bench::alternating(args = (10usize), setup = setup_rust_790a8363ea1aeb89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_790a8363ea1aeb89)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_790a8363ea1aeb89)]
    fn rust_790a8363ea1aeb89(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_790a8363ea1aeb89"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_790a8363ea1aeb89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_790A8363EA1AEB89,
        GROUP_NAME,
        "count_rust_org_jline_790a8363ea1aeb89"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_790a8363ea1aeb89)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_790a8363ea1aeb89)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_790a8363ea1aeb89)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_790a8363ea1aeb89)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_790a8363ea1aeb89)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_790a8363ea1aeb89)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_790a8363ea1aeb89)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_790a8363ea1aeb89)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_790a8363ea1aeb89)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_790a8363ea1aeb89)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_790a8363ea1aeb89)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_790a8363ea1aeb89)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_790a8363ea1aeb89)]
    fn reference_790a8363ea1aeb89(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_790a8363ea1aeb89"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a8aefb749bfb3d76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A8AEFB749BFB3D76,
        GROUP_NAME,
        "count_java_org_slf4j_a8aefb749bfb3d76"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a8aefb749bfb3d76)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a8aefb749bfb3d76)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a8aefb749bfb3d76)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a8aefb749bfb3d76)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a8aefb749bfb3d76)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a8aefb749bfb3d76)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a8aefb749bfb3d76)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a8aefb749bfb3d76)]
    #[bench::space_run(args = (8usize), setup = setup_native_a8aefb749bfb3d76)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a8aefb749bfb3d76)]
    #[bench::alternating(args = (10usize), setup = setup_native_a8aefb749bfb3d76)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a8aefb749bfb3d76)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a8aefb749bfb3d76)]
    fn native_a8aefb749bfb3d76(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a8aefb749bfb3d76"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a8aefb749bfb3d76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A8AEFB749BFB3D76,
        GROUP_NAME,
        "count_rust_org_slf4j_a8aefb749bfb3d76"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a8aefb749bfb3d76)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a8aefb749bfb3d76)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a8aefb749bfb3d76)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a8aefb749bfb3d76)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a8aefb749bfb3d76)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a8aefb749bfb3d76)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a8aefb749bfb3d76)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a8aefb749bfb3d76)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a8aefb749bfb3d76)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a8aefb749bfb3d76)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a8aefb749bfb3d76)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a8aefb749bfb3d76)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a8aefb749bfb3d76)]
    fn rust_a8aefb749bfb3d76(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a8aefb749bfb3d76"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a8aefb749bfb3d76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A8AEFB749BFB3D76,
        GROUP_NAME,
        "count_rust_org_slf4j_a8aefb749bfb3d76"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a8aefb749bfb3d76)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a8aefb749bfb3d76)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a8aefb749bfb3d76)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a8aefb749bfb3d76)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a8aefb749bfb3d76)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a8aefb749bfb3d76)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a8aefb749bfb3d76)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a8aefb749bfb3d76)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a8aefb749bfb3d76)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a8aefb749bfb3d76)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a8aefb749bfb3d76)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a8aefb749bfb3d76)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a8aefb749bfb3d76)]
    fn reference_a8aefb749bfb3d76(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a8aefb749bfb3d76"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bb2e0c5585a3ba74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BB2E0C5585A3BA74,
        GROUP_NAME,
        "count_java_org_apache_maven_resolver_bb2e0c5585a3ba74"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bb2e0c5585a3ba74)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bb2e0c5585a3ba74)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bb2e0c5585a3ba74)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bb2e0c5585a3ba74)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bb2e0c5585a3ba74)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bb2e0c5585a3ba74)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bb2e0c5585a3ba74)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bb2e0c5585a3ba74)]
    #[bench::space_run(args = (8usize), setup = setup_native_bb2e0c5585a3ba74)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bb2e0c5585a3ba74)]
    #[bench::alternating(args = (10usize), setup = setup_native_bb2e0c5585a3ba74)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bb2e0c5585a3ba74)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bb2e0c5585a3ba74)]
    fn native_bb2e0c5585a3ba74(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bb2e0c5585a3ba74"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb2e0c5585a3ba74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BB2E0C5585A3BA74,
        GROUP_NAME,
        "count_rust_org_apache_maven_resolver_bb2e0c5585a3ba74"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bb2e0c5585a3ba74)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb2e0c5585a3ba74)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb2e0c5585a3ba74)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb2e0c5585a3ba74)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb2e0c5585a3ba74)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb2e0c5585a3ba74)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb2e0c5585a3ba74)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb2e0c5585a3ba74)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb2e0c5585a3ba74)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb2e0c5585a3ba74)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb2e0c5585a3ba74)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb2e0c5585a3ba74)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb2e0c5585a3ba74)]
    fn rust_bb2e0c5585a3ba74(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb2e0c5585a3ba74"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb2e0c5585a3ba74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB2E0C5585A3BA74,
        GROUP_NAME,
        "count_rust_org_apache_maven_resolver_bb2e0c5585a3ba74"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb2e0c5585a3ba74)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb2e0c5585a3ba74)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb2e0c5585a3ba74)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb2e0c5585a3ba74)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb2e0c5585a3ba74)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb2e0c5585a3ba74)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb2e0c5585a3ba74)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb2e0c5585a3ba74)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb2e0c5585a3ba74)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb2e0c5585a3ba74)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb2e0c5585a3ba74)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb2e0c5585a3ba74)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb2e0c5585a3ba74)]
    fn reference_bb2e0c5585a3ba74(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb2e0c5585a3ba74"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dfb8ed2782b9154e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DFB8ED2782B9154E,
        GROUP_NAME,
        "count_java_org_apache_maven_wagon_dfb8ed2782b9154e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dfb8ed2782b9154e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dfb8ed2782b9154e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dfb8ed2782b9154e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dfb8ed2782b9154e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dfb8ed2782b9154e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dfb8ed2782b9154e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dfb8ed2782b9154e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dfb8ed2782b9154e)]
    #[bench::space_run(args = (8usize), setup = setup_native_dfb8ed2782b9154e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dfb8ed2782b9154e)]
    #[bench::alternating(args = (10usize), setup = setup_native_dfb8ed2782b9154e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dfb8ed2782b9154e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dfb8ed2782b9154e)]
    fn native_dfb8ed2782b9154e(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dfb8ed2782b9154e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dfb8ed2782b9154e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DFB8ED2782B9154E,
        GROUP_NAME,
        "count_rust_org_apache_maven_wagon_dfb8ed2782b9154e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dfb8ed2782b9154e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dfb8ed2782b9154e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dfb8ed2782b9154e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dfb8ed2782b9154e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dfb8ed2782b9154e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dfb8ed2782b9154e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dfb8ed2782b9154e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dfb8ed2782b9154e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dfb8ed2782b9154e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dfb8ed2782b9154e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dfb8ed2782b9154e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dfb8ed2782b9154e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dfb8ed2782b9154e)]
    fn rust_dfb8ed2782b9154e(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dfb8ed2782b9154e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dfb8ed2782b9154e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DFB8ED2782B9154E,
        GROUP_NAME,
        "count_rust_org_apache_maven_wagon_dfb8ed2782b9154e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dfb8ed2782b9154e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dfb8ed2782b9154e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dfb8ed2782b9154e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dfb8ed2782b9154e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dfb8ed2782b9154e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dfb8ed2782b9154e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dfb8ed2782b9154e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dfb8ed2782b9154e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dfb8ed2782b9154e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dfb8ed2782b9154e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dfb8ed2782b9154e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dfb8ed2782b9154e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dfb8ed2782b9154e)]
    fn reference_dfb8ed2782b9154e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dfb8ed2782b9154e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dafd0256a3162903(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DAFD0256A3162903,
        GROUP_NAME,
        "count_java_229_d_dafd0256a3162903"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dafd0256a3162903)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dafd0256a3162903)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dafd0256a3162903)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dafd0256a3162903)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dafd0256a3162903)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dafd0256a3162903)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dafd0256a3162903)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dafd0256a3162903)]
    #[bench::space_run(args = (8usize), setup = setup_native_dafd0256a3162903)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dafd0256a3162903)]
    #[bench::alternating(args = (10usize), setup = setup_native_dafd0256a3162903)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dafd0256a3162903)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dafd0256a3162903)]
    fn native_dafd0256a3162903(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dafd0256a3162903"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dafd0256a3162903(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DAFD0256A3162903, GROUP_NAME, "count_rust_229_d_dafd0256a3162903")]
    #[bench::empty(args = (0usize), setup = setup_rust_dafd0256a3162903)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dafd0256a3162903)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dafd0256a3162903)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dafd0256a3162903)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dafd0256a3162903)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dafd0256a3162903)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dafd0256a3162903)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dafd0256a3162903)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dafd0256a3162903)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dafd0256a3162903)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dafd0256a3162903)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dafd0256a3162903)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dafd0256a3162903)]
    fn rust_dafd0256a3162903(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dafd0256a3162903"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dafd0256a3162903(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DAFD0256A3162903,
        GROUP_NAME,
        "count_rust_229_d_dafd0256a3162903"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dafd0256a3162903)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dafd0256a3162903)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dafd0256a3162903)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dafd0256a3162903)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dafd0256a3162903)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dafd0256a3162903)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dafd0256a3162903)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dafd0256a3162903)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dafd0256a3162903)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dafd0256a3162903)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dafd0256a3162903)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dafd0256a3162903)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dafd0256a3162903)]
    fn reference_dafd0256a3162903(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dafd0256a3162903"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2bda74e4c45e6ea8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2BDA74E4C45E6EA8,
        GROUP_NAME,
        "count_rust_pattern_2bda74e4c45e6ea8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2bda74e4c45e6ea8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2bda74e4c45e6ea8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2bda74e4c45e6ea8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2bda74e4c45e6ea8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2bda74e4c45e6ea8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2bda74e4c45e6ea8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2bda74e4c45e6ea8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2bda74e4c45e6ea8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2bda74e4c45e6ea8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2bda74e4c45e6ea8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2bda74e4c45e6ea8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2bda74e4c45e6ea8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2bda74e4c45e6ea8)]
    fn rust_2bda74e4c45e6ea8(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2bda74e4c45e6ea8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2bda74e4c45e6ea8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2BDA74E4C45E6EA8,
        GROUP_NAME,
        "count_rust_pattern_2bda74e4c45e6ea8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2bda74e4c45e6ea8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2bda74e4c45e6ea8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2bda74e4c45e6ea8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2bda74e4c45e6ea8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2bda74e4c45e6ea8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2bda74e4c45e6ea8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2bda74e4c45e6ea8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2bda74e4c45e6ea8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2bda74e4c45e6ea8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2bda74e4c45e6ea8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2bda74e4c45e6ea8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2bda74e4c45e6ea8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2bda74e4c45e6ea8)]
    fn reference_2bda74e4c45e6ea8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2bda74e4c45e6ea8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_41fec94c31829833(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_41FEC94C31829833,
        GROUP_NAME,
        "count_java_pbewith_and_41fec94c31829833"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_41fec94c31829833)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_41fec94c31829833)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_41fec94c31829833)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_41fec94c31829833)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_41fec94c31829833)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_41fec94c31829833)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_41fec94c31829833)]
    #[bench::zero_run(args = (7usize), setup = setup_native_41fec94c31829833)]
    #[bench::space_run(args = (8usize), setup = setup_native_41fec94c31829833)]
    #[bench::newline_run(args = (9usize), setup = setup_native_41fec94c31829833)]
    #[bench::alternating(args = (10usize), setup = setup_native_41fec94c31829833)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_41fec94c31829833)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_41fec94c31829833)]
    fn native_41fec94c31829833(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_41fec94c31829833"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41fec94c31829833(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41FEC94C31829833,
        GROUP_NAME,
        "count_rust_pbewith_and_41fec94c31829833"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41fec94c31829833)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41fec94c31829833)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41fec94c31829833)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41fec94c31829833)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41fec94c31829833)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41fec94c31829833)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41fec94c31829833)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41fec94c31829833)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41fec94c31829833)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41fec94c31829833)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41fec94c31829833)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41fec94c31829833)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41fec94c31829833)]
    fn rust_41fec94c31829833(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41fec94c31829833"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41fec94c31829833(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41FEC94C31829833,
        GROUP_NAME,
        "count_rust_pbewith_and_41fec94c31829833"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41fec94c31829833)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41fec94c31829833)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41fec94c31829833)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41fec94c31829833)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41fec94c31829833)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41fec94c31829833)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41fec94c31829833)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41fec94c31829833)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41fec94c31829833)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41fec94c31829833)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41fec94c31829833)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41fec94c31829833)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41fec94c31829833)]
    fn reference_41fec94c31829833(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41fec94c31829833"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3551bbf5c95970e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3551BBF5C95970E1, GROUP_NAME, "count_rust_https_3551bbf5c95970e1")]
    #[bench::empty(args = (0usize), setup = setup_rust_3551bbf5c95970e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3551bbf5c95970e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3551bbf5c95970e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3551bbf5c95970e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3551bbf5c95970e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3551bbf5c95970e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3551bbf5c95970e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3551bbf5c95970e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3551bbf5c95970e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3551bbf5c95970e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3551bbf5c95970e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3551bbf5c95970e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3551bbf5c95970e1)]
    fn rust_3551bbf5c95970e1(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3551bbf5c95970e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3551bbf5c95970e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3551BBF5C95970E1,
        GROUP_NAME,
        "count_rust_https_3551bbf5c95970e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3551bbf5c95970e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3551bbf5c95970e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3551bbf5c95970e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3551bbf5c95970e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3551bbf5c95970e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3551bbf5c95970e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3551bbf5c95970e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3551bbf5c95970e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3551bbf5c95970e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3551bbf5c95970e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3551bbf5c95970e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3551bbf5c95970e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3551bbf5c95970e1)]
    fn reference_3551bbf5c95970e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3551bbf5c95970e1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_22ca70b577b53212(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_22CA70B577B53212,
        GROUP_NAME,
        "count_java_do_a_z_22ca70b577b53212"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_22ca70b577b53212)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_22ca70b577b53212)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_22ca70b577b53212)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_22ca70b577b53212)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_22ca70b577b53212)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_22ca70b577b53212)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_22ca70b577b53212)]
    #[bench::zero_run(args = (7usize), setup = setup_native_22ca70b577b53212)]
    #[bench::space_run(args = (8usize), setup = setup_native_22ca70b577b53212)]
    #[bench::newline_run(args = (9usize), setup = setup_native_22ca70b577b53212)]
    #[bench::alternating(args = (10usize), setup = setup_native_22ca70b577b53212)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_22ca70b577b53212)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_22ca70b577b53212)]
    fn native_22ca70b577b53212(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_22ca70b577b53212"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_22ca70b577b53212(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_22CA70B577B53212,
        GROUP_NAME,
        "count_rust_do_a_z_22ca70b577b53212"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_22ca70b577b53212)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_22ca70b577b53212)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_22ca70b577b53212)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_22ca70b577b53212)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_22ca70b577b53212)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_22ca70b577b53212)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_22ca70b577b53212)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_22ca70b577b53212)]
    #[bench::space_run(args = (8usize), setup = setup_rust_22ca70b577b53212)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_22ca70b577b53212)]
    #[bench::alternating(args = (10usize), setup = setup_rust_22ca70b577b53212)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_22ca70b577b53212)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_22ca70b577b53212)]
    fn rust_22ca70b577b53212(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_22ca70b577b53212"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_22ca70b577b53212(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_22CA70B577B53212,
        GROUP_NAME,
        "count_rust_do_a_z_22ca70b577b53212"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_22ca70b577b53212)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_22ca70b577b53212)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_22ca70b577b53212)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_22ca70b577b53212)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_22ca70b577b53212)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_22ca70b577b53212)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_22ca70b577b53212)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_22ca70b577b53212)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_22ca70b577b53212)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_22ca70b577b53212)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_22ca70b577b53212)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_22ca70b577b53212)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_22ca70b577b53212)]
    fn reference_22ca70b577b53212(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_22ca70b577b53212"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4e7bd1ba14510e66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4E7BD1BA14510E66,
        GROUP_NAME,
        "count_java_b_a_z_w_4e7bd1ba14510e66"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4e7bd1ba14510e66)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4e7bd1ba14510e66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4e7bd1ba14510e66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4e7bd1ba14510e66)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4e7bd1ba14510e66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4e7bd1ba14510e66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4e7bd1ba14510e66)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4e7bd1ba14510e66)]
    #[bench::space_run(args = (8usize), setup = setup_native_4e7bd1ba14510e66)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4e7bd1ba14510e66)]
    #[bench::alternating(args = (10usize), setup = setup_native_4e7bd1ba14510e66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4e7bd1ba14510e66)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4e7bd1ba14510e66)]
    fn native_4e7bd1ba14510e66(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4e7bd1ba14510e66"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e7bd1ba14510e66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4E7BD1BA14510E66,
        GROUP_NAME,
        "count_rust_b_a_z_w_4e7bd1ba14510e66"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4e7bd1ba14510e66)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e7bd1ba14510e66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e7bd1ba14510e66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e7bd1ba14510e66)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e7bd1ba14510e66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e7bd1ba14510e66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e7bd1ba14510e66)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e7bd1ba14510e66)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e7bd1ba14510e66)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e7bd1ba14510e66)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e7bd1ba14510e66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e7bd1ba14510e66)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e7bd1ba14510e66)]
    fn rust_4e7bd1ba14510e66(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e7bd1ba14510e66"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e7bd1ba14510e66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E7BD1BA14510E66,
        GROUP_NAME,
        "count_rust_b_a_z_w_4e7bd1ba14510e66"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e7bd1ba14510e66)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e7bd1ba14510e66)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e7bd1ba14510e66)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e7bd1ba14510e66)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e7bd1ba14510e66)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e7bd1ba14510e66)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e7bd1ba14510e66)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e7bd1ba14510e66)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e7bd1ba14510e66)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e7bd1ba14510e66)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e7bd1ba14510e66)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e7bd1ba14510e66)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e7bd1ba14510e66)]
    fn reference_4e7bd1ba14510e66(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e7bd1ba14510e66"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dab4ceb84bdf114a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DAB4CEB84BDF114A,
        GROUP_NAME,
        "count_java_blookup_s_join_s_dab4ceb84bdf114a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dab4ceb84bdf114a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dab4ceb84bdf114a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dab4ceb84bdf114a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dab4ceb84bdf114a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dab4ceb84bdf114a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dab4ceb84bdf114a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dab4ceb84bdf114a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dab4ceb84bdf114a)]
    #[bench::space_run(args = (8usize), setup = setup_native_dab4ceb84bdf114a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dab4ceb84bdf114a)]
    #[bench::alternating(args = (10usize), setup = setup_native_dab4ceb84bdf114a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dab4ceb84bdf114a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dab4ceb84bdf114a)]
    fn native_dab4ceb84bdf114a(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dab4ceb84bdf114a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dab4ceb84bdf114a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DAB4CEB84BDF114A,
        GROUP_NAME,
        "count_rust_blookup_s_join_s_dab4ceb84bdf114a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dab4ceb84bdf114a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dab4ceb84bdf114a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dab4ceb84bdf114a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dab4ceb84bdf114a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dab4ceb84bdf114a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dab4ceb84bdf114a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dab4ceb84bdf114a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dab4ceb84bdf114a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dab4ceb84bdf114a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dab4ceb84bdf114a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dab4ceb84bdf114a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dab4ceb84bdf114a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dab4ceb84bdf114a)]
    fn rust_dab4ceb84bdf114a(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dab4ceb84bdf114a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dab4ceb84bdf114a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DAB4CEB84BDF114A,
        GROUP_NAME,
        "count_rust_blookup_s_join_s_dab4ceb84bdf114a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dab4ceb84bdf114a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dab4ceb84bdf114a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dab4ceb84bdf114a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dab4ceb84bdf114a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dab4ceb84bdf114a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dab4ceb84bdf114a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dab4ceb84bdf114a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dab4ceb84bdf114a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dab4ceb84bdf114a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dab4ceb84bdf114a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dab4ceb84bdf114a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dab4ceb84bdf114a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dab4ceb84bdf114a)]
    fn reference_dab4ceb84bdf114a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dab4ceb84bdf114a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0df7426eb9210b57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0DF7426EB9210B57,
        GROUP_NAME,
        "count_java_cassandraversion_0df7426eb9210b57"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0df7426eb9210b57)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0df7426eb9210b57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0df7426eb9210b57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0df7426eb9210b57)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0df7426eb9210b57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0df7426eb9210b57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0df7426eb9210b57)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0df7426eb9210b57)]
    #[bench::space_run(args = (8usize), setup = setup_native_0df7426eb9210b57)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0df7426eb9210b57)]
    #[bench::alternating(args = (10usize), setup = setup_native_0df7426eb9210b57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0df7426eb9210b57)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0df7426eb9210b57)]
    fn native_0df7426eb9210b57(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0df7426eb9210b57"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0df7426eb9210b57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0DF7426EB9210B57,
        GROUP_NAME,
        "count_rust_cassandraversion_0df7426eb9210b57"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0df7426eb9210b57)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0df7426eb9210b57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0df7426eb9210b57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0df7426eb9210b57)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0df7426eb9210b57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0df7426eb9210b57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0df7426eb9210b57)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0df7426eb9210b57)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0df7426eb9210b57)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0df7426eb9210b57)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0df7426eb9210b57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0df7426eb9210b57)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0df7426eb9210b57)]
    fn rust_0df7426eb9210b57(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0df7426eb9210b57"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0df7426eb9210b57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0DF7426EB9210B57,
        GROUP_NAME,
        "count_rust_cassandraversion_0df7426eb9210b57"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0df7426eb9210b57)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0df7426eb9210b57)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0df7426eb9210b57)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0df7426eb9210b57)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0df7426eb9210b57)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0df7426eb9210b57)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0df7426eb9210b57)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0df7426eb9210b57)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0df7426eb9210b57)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0df7426eb9210b57)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0df7426eb9210b57)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0df7426eb9210b57)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0df7426eb9210b57)]
    fn reference_0df7426eb9210b57(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0df7426eb9210b57"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e98f5f62e65edc08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E98F5F62E65EDC08,
        GROUP_NAME,
        "count_java_pattern_e98f5f62e65edc08"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e98f5f62e65edc08)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e98f5f62e65edc08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e98f5f62e65edc08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e98f5f62e65edc08)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e98f5f62e65edc08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e98f5f62e65edc08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e98f5f62e65edc08)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e98f5f62e65edc08)]
    #[bench::space_run(args = (8usize), setup = setup_native_e98f5f62e65edc08)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e98f5f62e65edc08)]
    #[bench::alternating(args = (10usize), setup = setup_native_e98f5f62e65edc08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e98f5f62e65edc08)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e98f5f62e65edc08)]
    fn native_e98f5f62e65edc08(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e98f5f62e65edc08"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e98f5f62e65edc08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E98F5F62E65EDC08,
        GROUP_NAME,
        "count_rust_pattern_e98f5f62e65edc08"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e98f5f62e65edc08)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e98f5f62e65edc08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e98f5f62e65edc08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e98f5f62e65edc08)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e98f5f62e65edc08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e98f5f62e65edc08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e98f5f62e65edc08)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e98f5f62e65edc08)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e98f5f62e65edc08)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e98f5f62e65edc08)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e98f5f62e65edc08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e98f5f62e65edc08)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e98f5f62e65edc08)]
    fn rust_e98f5f62e65edc08(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e98f5f62e65edc08"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e98f5f62e65edc08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E98F5F62E65EDC08,
        GROUP_NAME,
        "count_rust_pattern_e98f5f62e65edc08"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e98f5f62e65edc08)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e98f5f62e65edc08)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e98f5f62e65edc08)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e98f5f62e65edc08)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e98f5f62e65edc08)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e98f5f62e65edc08)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e98f5f62e65edc08)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e98f5f62e65edc08)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e98f5f62e65edc08)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e98f5f62e65edc08)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e98f5f62e65edc08)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e98f5f62e65edc08)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e98f5f62e65edc08)]
    fn reference_e98f5f62e65edc08(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e98f5f62e65edc08"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dd48c6a52235cea3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DD48C6A52235CEA3,
        GROUP_NAME,
        "count_java_0_9_0_9_dd48c6a52235cea3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dd48c6a52235cea3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dd48c6a52235cea3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dd48c6a52235cea3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dd48c6a52235cea3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dd48c6a52235cea3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dd48c6a52235cea3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dd48c6a52235cea3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dd48c6a52235cea3)]
    #[bench::space_run(args = (8usize), setup = setup_native_dd48c6a52235cea3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dd48c6a52235cea3)]
    #[bench::alternating(args = (10usize), setup = setup_native_dd48c6a52235cea3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dd48c6a52235cea3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dd48c6a52235cea3)]
    fn native_dd48c6a52235cea3(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dd48c6a52235cea3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd48c6a52235cea3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD48C6A52235CEA3,
        GROUP_NAME,
        "count_rust_0_9_0_9_dd48c6a52235cea3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd48c6a52235cea3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd48c6a52235cea3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd48c6a52235cea3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd48c6a52235cea3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd48c6a52235cea3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd48c6a52235cea3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd48c6a52235cea3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd48c6a52235cea3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd48c6a52235cea3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd48c6a52235cea3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd48c6a52235cea3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd48c6a52235cea3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd48c6a52235cea3)]
    fn rust_dd48c6a52235cea3(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd48c6a52235cea3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd48c6a52235cea3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD48C6A52235CEA3,
        GROUP_NAME,
        "count_rust_0_9_0_9_dd48c6a52235cea3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd48c6a52235cea3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd48c6a52235cea3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd48c6a52235cea3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd48c6a52235cea3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd48c6a52235cea3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd48c6a52235cea3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd48c6a52235cea3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd48c6a52235cea3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd48c6a52235cea3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd48c6a52235cea3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd48c6a52235cea3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd48c6a52235cea3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd48c6a52235cea3)]
    fn reference_dd48c6a52235cea3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd48c6a52235cea3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e2e5cfe1882c575d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_E2E5CFE1882C575D, GROUP_NAME, "count_java_0_9_e2e5cfe1882c575d")]
    #[bench::empty(args = (0usize), setup = setup_native_e2e5cfe1882c575d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e2e5cfe1882c575d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e2e5cfe1882c575d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e2e5cfe1882c575d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e2e5cfe1882c575d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e2e5cfe1882c575d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e2e5cfe1882c575d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e2e5cfe1882c575d)]
    #[bench::space_run(args = (8usize), setup = setup_native_e2e5cfe1882c575d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e2e5cfe1882c575d)]
    #[bench::alternating(args = (10usize), setup = setup_native_e2e5cfe1882c575d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e2e5cfe1882c575d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e2e5cfe1882c575d)]
    fn native_e2e5cfe1882c575d(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e2e5cfe1882c575d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2e5cfe1882c575d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E2E5CFE1882C575D, GROUP_NAME, "count_rust_0_9_e2e5cfe1882c575d")]
    #[bench::empty(args = (0usize), setup = setup_rust_e2e5cfe1882c575d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2e5cfe1882c575d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2e5cfe1882c575d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2e5cfe1882c575d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2e5cfe1882c575d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2e5cfe1882c575d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2e5cfe1882c575d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2e5cfe1882c575d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2e5cfe1882c575d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2e5cfe1882c575d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2e5cfe1882c575d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2e5cfe1882c575d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2e5cfe1882c575d)]
    fn rust_e2e5cfe1882c575d(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2e5cfe1882c575d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2e5cfe1882c575d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2E5CFE1882C575D,
        GROUP_NAME,
        "count_rust_0_9_e2e5cfe1882c575d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2e5cfe1882c575d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2e5cfe1882c575d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2e5cfe1882c575d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2e5cfe1882c575d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2e5cfe1882c575d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2e5cfe1882c575d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2e5cfe1882c575d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2e5cfe1882c575d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2e5cfe1882c575d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2e5cfe1882c575d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2e5cfe1882c575d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2e5cfe1882c575d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2e5cfe1882c575d)]
    fn reference_e2e5cfe1882c575d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2e5cfe1882c575d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_faad4a07d96b30a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FAAD4A07D96B30A5,
        GROUP_NAME,
        "count_java_s_xx_maxdirectmemorysize_s_faad4a07d96b30a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_faad4a07d96b30a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_faad4a07d96b30a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_faad4a07d96b30a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_faad4a07d96b30a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_faad4a07d96b30a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_faad4a07d96b30a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_faad4a07d96b30a5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_faad4a07d96b30a5)]
    #[bench::space_run(args = (8usize), setup = setup_native_faad4a07d96b30a5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_faad4a07d96b30a5)]
    #[bench::alternating(args = (10usize), setup = setup_native_faad4a07d96b30a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_faad4a07d96b30a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_faad4a07d96b30a5)]
    fn native_faad4a07d96b30a5(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_faad4a07d96b30a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_faad4a07d96b30a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FAAD4A07D96B30A5,
        GROUP_NAME,
        "count_rust_s_xx_maxdirectmemorysize_s_faad4a07d96b30a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_faad4a07d96b30a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_faad4a07d96b30a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_faad4a07d96b30a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_faad4a07d96b30a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_faad4a07d96b30a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_faad4a07d96b30a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_faad4a07d96b30a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_faad4a07d96b30a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_faad4a07d96b30a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_faad4a07d96b30a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_faad4a07d96b30a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_faad4a07d96b30a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_faad4a07d96b30a5)]
    fn rust_faad4a07d96b30a5(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_faad4a07d96b30a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_faad4a07d96b30a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FAAD4A07D96B30A5,
        GROUP_NAME,
        "count_rust_s_xx_maxdirectmemorysize_s_faad4a07d96b30a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_faad4a07d96b30a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_faad4a07d96b30a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_faad4a07d96b30a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_faad4a07d96b30a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_faad4a07d96b30a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_faad4a07d96b30a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_faad4a07d96b30a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_faad4a07d96b30a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_faad4a07d96b30a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_faad4a07d96b30a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_faad4a07d96b30a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_faad4a07d96b30a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_faad4a07d96b30a5)]
    fn reference_faad4a07d96b30a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_faad4a07d96b30a5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e3363934234757ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E3363934234757ED,
        GROUP_NAME,
        "count_java_hh_tt_mm_ll_e3363934234757ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e3363934234757ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e3363934234757ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e3363934234757ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e3363934234757ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e3363934234757ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e3363934234757ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e3363934234757ed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e3363934234757ed)]
    #[bench::space_run(args = (8usize), setup = setup_native_e3363934234757ed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e3363934234757ed)]
    #[bench::alternating(args = (10usize), setup = setup_native_e3363934234757ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e3363934234757ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e3363934234757ed)]
    fn native_e3363934234757ed(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e3363934234757ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e3363934234757ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E3363934234757ED,
        GROUP_NAME,
        "count_rust_hh_tt_mm_ll_e3363934234757ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e3363934234757ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3363934234757ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3363934234757ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3363934234757ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3363934234757ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3363934234757ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3363934234757ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3363934234757ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3363934234757ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3363934234757ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3363934234757ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3363934234757ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3363934234757ed)]
    fn rust_e3363934234757ed(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3363934234757ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3363934234757ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3363934234757ED,
        GROUP_NAME,
        "count_rust_hh_tt_mm_ll_e3363934234757ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3363934234757ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3363934234757ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3363934234757ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3363934234757ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3363934234757ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3363934234757ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3363934234757ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3363934234757ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3363934234757ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3363934234757ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3363934234757ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3363934234757ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3363934234757ed)]
    fn reference_e3363934234757ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3363934234757ed"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eb7e3c4f27f05e8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_EB7E3C4F27F05E8F, GROUP_NAME, "count_java_d_eb7e3c4f27f05e8f")]
    #[bench::empty(args = (0usize), setup = setup_native_eb7e3c4f27f05e8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eb7e3c4f27f05e8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eb7e3c4f27f05e8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eb7e3c4f27f05e8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eb7e3c4f27f05e8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eb7e3c4f27f05e8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eb7e3c4f27f05e8f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eb7e3c4f27f05e8f)]
    #[bench::space_run(args = (8usize), setup = setup_native_eb7e3c4f27f05e8f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eb7e3c4f27f05e8f)]
    #[bench::alternating(args = (10usize), setup = setup_native_eb7e3c4f27f05e8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eb7e3c4f27f05e8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eb7e3c4f27f05e8f)]
    fn native_eb7e3c4f27f05e8f(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eb7e3c4f27f05e8f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb7e3c4f27f05e8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EB7E3C4F27F05E8F, GROUP_NAME, "count_rust_d_eb7e3c4f27f05e8f")]
    #[bench::empty(args = (0usize), setup = setup_rust_eb7e3c4f27f05e8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb7e3c4f27f05e8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb7e3c4f27f05e8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb7e3c4f27f05e8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb7e3c4f27f05e8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb7e3c4f27f05e8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb7e3c4f27f05e8f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb7e3c4f27f05e8f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb7e3c4f27f05e8f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb7e3c4f27f05e8f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb7e3c4f27f05e8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb7e3c4f27f05e8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb7e3c4f27f05e8f)]
    fn rust_eb7e3c4f27f05e8f(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb7e3c4f27f05e8f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb7e3c4f27f05e8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB7E3C4F27F05E8F,
        GROUP_NAME,
        "count_rust_d_eb7e3c4f27f05e8f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb7e3c4f27f05e8f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb7e3c4f27f05e8f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb7e3c4f27f05e8f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb7e3c4f27f05e8f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb7e3c4f27f05e8f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb7e3c4f27f05e8f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb7e3c4f27f05e8f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb7e3c4f27f05e8f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb7e3c4f27f05e8f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb7e3c4f27f05e8f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb7e3c4f27f05e8f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb7e3c4f27f05e8f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb7e3c4f27f05e8f)]
    fn reference_eb7e3c4f27f05e8f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb7e3c4f27f05e8f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5e2fffa175b98f8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5E2FFFA175B98F8F,
        GROUP_NAME,
        "count_java_p_alpha_b_5e2fffa175b98f8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5e2fffa175b98f8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e2fffa175b98f8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e2fffa175b98f8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e2fffa175b98f8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e2fffa175b98f8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e2fffa175b98f8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e2fffa175b98f8f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e2fffa175b98f8f)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e2fffa175b98f8f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e2fffa175b98f8f)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e2fffa175b98f8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e2fffa175b98f8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e2fffa175b98f8f)]
    fn native_5e2fffa175b98f8f(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e2fffa175b98f8f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e2fffa175b98f8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E2FFFA175B98F8F,
        GROUP_NAME,
        "count_rust_p_alpha_b_5e2fffa175b98f8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e2fffa175b98f8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e2fffa175b98f8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e2fffa175b98f8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e2fffa175b98f8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e2fffa175b98f8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e2fffa175b98f8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e2fffa175b98f8f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e2fffa175b98f8f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e2fffa175b98f8f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e2fffa175b98f8f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e2fffa175b98f8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e2fffa175b98f8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e2fffa175b98f8f)]
    fn rust_5e2fffa175b98f8f(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e2fffa175b98f8f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e2fffa175b98f8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E2FFFA175B98F8F,
        GROUP_NAME,
        "count_rust_p_alpha_b_5e2fffa175b98f8f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e2fffa175b98f8f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e2fffa175b98f8f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e2fffa175b98f8f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e2fffa175b98f8f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e2fffa175b98f8f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e2fffa175b98f8f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e2fffa175b98f8f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e2fffa175b98f8f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e2fffa175b98f8f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e2fffa175b98f8f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e2fffa175b98f8f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e2fffa175b98f8f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e2fffa175b98f8f)]
    fn reference_5e2fffa175b98f8f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e2fffa175b98f8f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_79a2cda6648957e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_79A2CDA6648957E3, GROUP_NAME, "count_java_0_9_79a2cda6648957e3")]
    #[bench::empty(args = (0usize), setup = setup_native_79a2cda6648957e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_79a2cda6648957e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_79a2cda6648957e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_79a2cda6648957e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_79a2cda6648957e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_79a2cda6648957e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_79a2cda6648957e3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_79a2cda6648957e3)]
    #[bench::space_run(args = (8usize), setup = setup_native_79a2cda6648957e3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_79a2cda6648957e3)]
    #[bench::alternating(args = (10usize), setup = setup_native_79a2cda6648957e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_79a2cda6648957e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_79a2cda6648957e3)]
    fn native_79a2cda6648957e3(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_79a2cda6648957e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_79a2cda6648957e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_79A2CDA6648957E3, GROUP_NAME, "count_rust_0_9_79a2cda6648957e3")]
    #[bench::empty(args = (0usize), setup = setup_rust_79a2cda6648957e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_79a2cda6648957e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_79a2cda6648957e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_79a2cda6648957e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_79a2cda6648957e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_79a2cda6648957e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_79a2cda6648957e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_79a2cda6648957e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_79a2cda6648957e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_79a2cda6648957e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_79a2cda6648957e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_79a2cda6648957e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_79a2cda6648957e3)]
    fn rust_79a2cda6648957e3(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_79a2cda6648957e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_79a2cda6648957e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_79A2CDA6648957E3,
        GROUP_NAME,
        "count_rust_0_9_79a2cda6648957e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_79a2cda6648957e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_79a2cda6648957e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_79a2cda6648957e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_79a2cda6648957e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_79a2cda6648957e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_79a2cda6648957e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_79a2cda6648957e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_79a2cda6648957e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_79a2cda6648957e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_79a2cda6648957e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_79a2cda6648957e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_79a2cda6648957e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_79a2cda6648957e3)]
    fn reference_79a2cda6648957e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_79a2cda6648957e3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8e09aa85eb0a6e8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8E09AA85EB0A6E8F,
        GROUP_NAME,
        "count_java_from_8e09aa85eb0a6e8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8e09aa85eb0a6e8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8e09aa85eb0a6e8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8e09aa85eb0a6e8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8e09aa85eb0a6e8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8e09aa85eb0a6e8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8e09aa85eb0a6e8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8e09aa85eb0a6e8f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8e09aa85eb0a6e8f)]
    #[bench::space_run(args = (8usize), setup = setup_native_8e09aa85eb0a6e8f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8e09aa85eb0a6e8f)]
    #[bench::alternating(args = (10usize), setup = setup_native_8e09aa85eb0a6e8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8e09aa85eb0a6e8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8e09aa85eb0a6e8f)]
    fn native_8e09aa85eb0a6e8f(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8e09aa85eb0a6e8f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e09aa85eb0a6e8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8E09AA85EB0A6E8F, GROUP_NAME, "count_rust_from_8e09aa85eb0a6e8f")]
    #[bench::empty(args = (0usize), setup = setup_rust_8e09aa85eb0a6e8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e09aa85eb0a6e8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e09aa85eb0a6e8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e09aa85eb0a6e8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e09aa85eb0a6e8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e09aa85eb0a6e8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e09aa85eb0a6e8f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e09aa85eb0a6e8f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e09aa85eb0a6e8f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e09aa85eb0a6e8f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e09aa85eb0a6e8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e09aa85eb0a6e8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e09aa85eb0a6e8f)]
    fn rust_8e09aa85eb0a6e8f(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e09aa85eb0a6e8f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e09aa85eb0a6e8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E09AA85EB0A6E8F,
        GROUP_NAME,
        "count_rust_from_8e09aa85eb0a6e8f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e09aa85eb0a6e8f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e09aa85eb0a6e8f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e09aa85eb0a6e8f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e09aa85eb0a6e8f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e09aa85eb0a6e8f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e09aa85eb0a6e8f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e09aa85eb0a6e8f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e09aa85eb0a6e8f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e09aa85eb0a6e8f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e09aa85eb0a6e8f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e09aa85eb0a6e8f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e09aa85eb0a6e8f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e09aa85eb0a6e8f)]
    fn reference_8e09aa85eb0a6e8f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e09aa85eb0a6e8f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9e61a554ea944ee3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9E61A554EA944EE3,
        GROUP_NAME,
        "count_java_pattern_9e61a554ea944ee3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9e61a554ea944ee3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9e61a554ea944ee3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9e61a554ea944ee3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9e61a554ea944ee3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9e61a554ea944ee3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9e61a554ea944ee3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9e61a554ea944ee3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9e61a554ea944ee3)]
    #[bench::space_run(args = (8usize), setup = setup_native_9e61a554ea944ee3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9e61a554ea944ee3)]
    #[bench::alternating(args = (10usize), setup = setup_native_9e61a554ea944ee3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9e61a554ea944ee3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9e61a554ea944ee3)]
    fn native_9e61a554ea944ee3(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9e61a554ea944ee3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e61a554ea944ee3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9E61A554EA944EE3,
        GROUP_NAME,
        "count_rust_pattern_9e61a554ea944ee3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9e61a554ea944ee3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e61a554ea944ee3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e61a554ea944ee3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e61a554ea944ee3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e61a554ea944ee3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e61a554ea944ee3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e61a554ea944ee3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e61a554ea944ee3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e61a554ea944ee3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e61a554ea944ee3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e61a554ea944ee3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e61a554ea944ee3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e61a554ea944ee3)]
    fn rust_9e61a554ea944ee3(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e61a554ea944ee3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e61a554ea944ee3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E61A554EA944EE3,
        GROUP_NAME,
        "count_rust_pattern_9e61a554ea944ee3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e61a554ea944ee3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e61a554ea944ee3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e61a554ea944ee3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e61a554ea944ee3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e61a554ea944ee3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e61a554ea944ee3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e61a554ea944ee3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e61a554ea944ee3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e61a554ea944ee3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e61a554ea944ee3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e61a554ea944ee3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e61a554ea944ee3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e61a554ea944ee3)]
    fn reference_9e61a554ea944ee3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e61a554ea944ee3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d00826d88ce9ad97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D00826D88CE9AD97,
        GROUP_NAME,
        "count_java_by_generator_d00826d88ce9ad97"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d00826d88ce9ad97)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d00826d88ce9ad97)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d00826d88ce9ad97)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d00826d88ce9ad97)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d00826d88ce9ad97)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d00826d88ce9ad97)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d00826d88ce9ad97)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d00826d88ce9ad97)]
    #[bench::space_run(args = (8usize), setup = setup_native_d00826d88ce9ad97)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d00826d88ce9ad97)]
    #[bench::alternating(args = (10usize), setup = setup_native_d00826d88ce9ad97)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d00826d88ce9ad97)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d00826d88ce9ad97)]
    fn native_d00826d88ce9ad97(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d00826d88ce9ad97"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d00826d88ce9ad97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D00826D88CE9AD97,
        GROUP_NAME,
        "count_rust_by_generator_d00826d88ce9ad97"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d00826d88ce9ad97)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d00826d88ce9ad97)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d00826d88ce9ad97)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d00826d88ce9ad97)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d00826d88ce9ad97)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d00826d88ce9ad97)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d00826d88ce9ad97)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d00826d88ce9ad97)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d00826d88ce9ad97)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d00826d88ce9ad97)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d00826d88ce9ad97)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d00826d88ce9ad97)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d00826d88ce9ad97)]
    fn rust_d00826d88ce9ad97(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d00826d88ce9ad97"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d00826d88ce9ad97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D00826D88CE9AD97,
        GROUP_NAME,
        "count_rust_by_generator_d00826d88ce9ad97"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d00826d88ce9ad97)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d00826d88ce9ad97)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d00826d88ce9ad97)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d00826d88ce9ad97)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d00826d88ce9ad97)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d00826d88ce9ad97)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d00826d88ce9ad97)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d00826d88ce9ad97)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d00826d88ce9ad97)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d00826d88ce9ad97)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d00826d88ce9ad97)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d00826d88ce9ad97)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d00826d88ce9ad97)]
    fn reference_d00826d88ce9ad97(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d00826d88ce9ad97"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e9b5a96468d9602f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E9B5A96468D9602F,
        GROUP_NAME,
        "count_java_w_s_w_s_e9b5a96468d9602f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e9b5a96468d9602f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e9b5a96468d9602f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e9b5a96468d9602f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e9b5a96468d9602f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e9b5a96468d9602f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e9b5a96468d9602f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e9b5a96468d9602f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e9b5a96468d9602f)]
    #[bench::space_run(args = (8usize), setup = setup_native_e9b5a96468d9602f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e9b5a96468d9602f)]
    #[bench::alternating(args = (10usize), setup = setup_native_e9b5a96468d9602f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e9b5a96468d9602f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e9b5a96468d9602f)]
    fn native_e9b5a96468d9602f(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e9b5a96468d9602f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9b5a96468d9602f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9B5A96468D9602F,
        GROUP_NAME,
        "count_rust_w_s_w_s_e9b5a96468d9602f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9b5a96468d9602f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9b5a96468d9602f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9b5a96468d9602f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9b5a96468d9602f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9b5a96468d9602f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9b5a96468d9602f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9b5a96468d9602f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9b5a96468d9602f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9b5a96468d9602f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9b5a96468d9602f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9b5a96468d9602f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9b5a96468d9602f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9b5a96468d9602f)]
    fn rust_e9b5a96468d9602f(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9b5a96468d9602f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9b5a96468d9602f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9B5A96468D9602F,
        GROUP_NAME,
        "count_rust_w_s_w_s_e9b5a96468d9602f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9b5a96468d9602f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9b5a96468d9602f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9b5a96468d9602f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9b5a96468d9602f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9b5a96468d9602f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9b5a96468d9602f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9b5a96468d9602f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9b5a96468d9602f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9b5a96468d9602f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9b5a96468d9602f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9b5a96468d9602f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9b5a96468d9602f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9b5a96468d9602f)]
    fn reference_e9b5a96468d9602f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9b5a96468d9602f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_827ea415694bab86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_827EA415694BAB86,
        GROUP_NAME,
        "count_java_w_s_w_s_827ea415694bab86"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_827ea415694bab86)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_827ea415694bab86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_827ea415694bab86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_827ea415694bab86)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_827ea415694bab86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_827ea415694bab86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_827ea415694bab86)]
    #[bench::zero_run(args = (7usize), setup = setup_native_827ea415694bab86)]
    #[bench::space_run(args = (8usize), setup = setup_native_827ea415694bab86)]
    #[bench::newline_run(args = (9usize), setup = setup_native_827ea415694bab86)]
    #[bench::alternating(args = (10usize), setup = setup_native_827ea415694bab86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_827ea415694bab86)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_827ea415694bab86)]
    fn native_827ea415694bab86(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_827ea415694bab86"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_827ea415694bab86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_827EA415694BAB86,
        GROUP_NAME,
        "count_rust_w_s_w_s_827ea415694bab86"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_827ea415694bab86)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_827ea415694bab86)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_827ea415694bab86)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_827ea415694bab86)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_827ea415694bab86)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_827ea415694bab86)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_827ea415694bab86)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_827ea415694bab86)]
    #[bench::space_run(args = (8usize), setup = setup_rust_827ea415694bab86)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_827ea415694bab86)]
    #[bench::alternating(args = (10usize), setup = setup_rust_827ea415694bab86)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_827ea415694bab86)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_827ea415694bab86)]
    fn rust_827ea415694bab86(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_827ea415694bab86"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_827ea415694bab86(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_827EA415694BAB86,
        GROUP_NAME,
        "count_rust_w_s_w_s_827ea415694bab86"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_827ea415694bab86)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_827ea415694bab86)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_827ea415694bab86)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_827ea415694bab86)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_827ea415694bab86)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_827ea415694bab86)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_827ea415694bab86)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_827ea415694bab86)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_827ea415694bab86)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_827ea415694bab86)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_827ea415694bab86)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_827ea415694bab86)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_827ea415694bab86)]
    fn reference_827ea415694bab86(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_827ea415694bab86"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c24808f876ef9b2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C24808F876EF9B2E,
        GROUP_NAME,
        "count_java_srcfg_d_c24808f876ef9b2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c24808f876ef9b2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c24808f876ef9b2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c24808f876ef9b2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c24808f876ef9b2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c24808f876ef9b2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c24808f876ef9b2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c24808f876ef9b2e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c24808f876ef9b2e)]
    #[bench::space_run(args = (8usize), setup = setup_native_c24808f876ef9b2e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c24808f876ef9b2e)]
    #[bench::alternating(args = (10usize), setup = setup_native_c24808f876ef9b2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c24808f876ef9b2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c24808f876ef9b2e)]
    fn native_c24808f876ef9b2e(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c24808f876ef9b2e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c24808f876ef9b2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C24808F876EF9B2E,
        GROUP_NAME,
        "count_rust_srcfg_d_c24808f876ef9b2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c24808f876ef9b2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c24808f876ef9b2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c24808f876ef9b2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c24808f876ef9b2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c24808f876ef9b2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c24808f876ef9b2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c24808f876ef9b2e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c24808f876ef9b2e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c24808f876ef9b2e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c24808f876ef9b2e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c24808f876ef9b2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c24808f876ef9b2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c24808f876ef9b2e)]
    fn rust_c24808f876ef9b2e(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c24808f876ef9b2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c24808f876ef9b2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C24808F876EF9B2E,
        GROUP_NAME,
        "count_rust_srcfg_d_c24808f876ef9b2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c24808f876ef9b2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c24808f876ef9b2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c24808f876ef9b2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c24808f876ef9b2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c24808f876ef9b2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c24808f876ef9b2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c24808f876ef9b2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c24808f876ef9b2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c24808f876ef9b2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c24808f876ef9b2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c24808f876ef9b2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c24808f876ef9b2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c24808f876ef9b2e)]
    fn reference_c24808f876ef9b2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c24808f876ef9b2e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a79b19cb771c29c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A79B19CB771C29C1,
        GROUP_NAME,
        "count_java_w_2_3_a79b19cb771c29c1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a79b19cb771c29c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a79b19cb771c29c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a79b19cb771c29c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a79b19cb771c29c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a79b19cb771c29c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a79b19cb771c29c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a79b19cb771c29c1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a79b19cb771c29c1)]
    #[bench::space_run(args = (8usize), setup = setup_native_a79b19cb771c29c1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a79b19cb771c29c1)]
    #[bench::alternating(args = (10usize), setup = setup_native_a79b19cb771c29c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a79b19cb771c29c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a79b19cb771c29c1)]
    fn native_a79b19cb771c29c1(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a79b19cb771c29c1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a79b19cb771c29c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A79B19CB771C29C1, GROUP_NAME, "count_rust_w_2_3_a79b19cb771c29c1")]
    #[bench::empty(args = (0usize), setup = setup_rust_a79b19cb771c29c1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a79b19cb771c29c1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a79b19cb771c29c1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a79b19cb771c29c1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a79b19cb771c29c1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a79b19cb771c29c1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a79b19cb771c29c1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a79b19cb771c29c1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a79b19cb771c29c1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a79b19cb771c29c1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a79b19cb771c29c1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a79b19cb771c29c1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a79b19cb771c29c1)]
    fn rust_a79b19cb771c29c1(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a79b19cb771c29c1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a79b19cb771c29c1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A79B19CB771C29C1,
        GROUP_NAME,
        "count_rust_w_2_3_a79b19cb771c29c1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a79b19cb771c29c1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a79b19cb771c29c1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a79b19cb771c29c1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a79b19cb771c29c1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a79b19cb771c29c1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a79b19cb771c29c1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a79b19cb771c29c1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a79b19cb771c29c1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a79b19cb771c29c1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a79b19cb771c29c1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a79b19cb771c29c1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a79b19cb771c29c1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a79b19cb771c29c1)]
    fn reference_a79b19cb771c29c1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a79b19cb771c29c1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a4936558a6415dd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A4936558A6415DD1,
        GROUP_NAME,
        "count_java_pattern_a4936558a6415dd1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a4936558a6415dd1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a4936558a6415dd1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a4936558a6415dd1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a4936558a6415dd1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a4936558a6415dd1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a4936558a6415dd1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a4936558a6415dd1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a4936558a6415dd1)]
    #[bench::space_run(args = (8usize), setup = setup_native_a4936558a6415dd1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a4936558a6415dd1)]
    #[bench::alternating(args = (10usize), setup = setup_native_a4936558a6415dd1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a4936558a6415dd1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a4936558a6415dd1)]
    fn native_a4936558a6415dd1(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a4936558a6415dd1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a4936558a6415dd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A4936558A6415DD1,
        GROUP_NAME,
        "count_rust_pattern_a4936558a6415dd1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a4936558a6415dd1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a4936558a6415dd1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a4936558a6415dd1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a4936558a6415dd1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a4936558a6415dd1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a4936558a6415dd1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a4936558a6415dd1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a4936558a6415dd1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a4936558a6415dd1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a4936558a6415dd1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a4936558a6415dd1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a4936558a6415dd1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a4936558a6415dd1)]
    fn rust_a4936558a6415dd1(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a4936558a6415dd1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a4936558a6415dd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A4936558A6415DD1,
        GROUP_NAME,
        "count_rust_pattern_a4936558a6415dd1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a4936558a6415dd1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a4936558a6415dd1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a4936558a6415dd1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a4936558a6415dd1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a4936558a6415dd1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a4936558a6415dd1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a4936558a6415dd1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a4936558a6415dd1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a4936558a6415dd1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a4936558a6415dd1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a4936558a6415dd1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a4936558a6415dd1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a4936558a6415dd1)]
    fn reference_a4936558a6415dd1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a4936558a6415dd1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e2c6b70108076b1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E2C6B70108076B1E,
        GROUP_NAME,
        "count_java_pattern_e2c6b70108076b1e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e2c6b70108076b1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e2c6b70108076b1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e2c6b70108076b1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e2c6b70108076b1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e2c6b70108076b1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e2c6b70108076b1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e2c6b70108076b1e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e2c6b70108076b1e)]
    #[bench::space_run(args = (8usize), setup = setup_native_e2c6b70108076b1e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e2c6b70108076b1e)]
    #[bench::alternating(args = (10usize), setup = setup_native_e2c6b70108076b1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e2c6b70108076b1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e2c6b70108076b1e)]
    fn native_e2c6b70108076b1e(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e2c6b70108076b1e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2c6b70108076b1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E2C6B70108076B1E,
        GROUP_NAME,
        "count_rust_pattern_e2c6b70108076b1e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e2c6b70108076b1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2c6b70108076b1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2c6b70108076b1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2c6b70108076b1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2c6b70108076b1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2c6b70108076b1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2c6b70108076b1e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2c6b70108076b1e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2c6b70108076b1e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2c6b70108076b1e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2c6b70108076b1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2c6b70108076b1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2c6b70108076b1e)]
    fn rust_e2c6b70108076b1e(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2c6b70108076b1e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2c6b70108076b1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2C6B70108076B1E,
        GROUP_NAME,
        "count_rust_pattern_e2c6b70108076b1e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2c6b70108076b1e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2c6b70108076b1e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2c6b70108076b1e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2c6b70108076b1e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2c6b70108076b1e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2c6b70108076b1e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2c6b70108076b1e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2c6b70108076b1e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2c6b70108076b1e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2c6b70108076b1e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2c6b70108076b1e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2c6b70108076b1e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2c6b70108076b1e)]
    fn reference_e2c6b70108076b1e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2c6b70108076b1e"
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
                criterion::BenchmarkId::new(NATIVE_1138FAC980CD75BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1138fac980cd75bc(regime);
                    bencher.iter(|| native_1138fac980cd75bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1138FAC980CD75BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1138fac980cd75bc(regime);
                    bencher.iter(|| rust_1138fac980cd75bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1138FAC980CD75BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1138fac980cd75bc(regime);
                    bencher.iter(|| reference_1138fac980cd75bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_324043C8F8976175.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_324043c8f8976175(regime);
                    bencher.iter(|| native_324043c8f8976175(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_324043C8F8976175.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_324043c8f8976175(regime);
                    bencher.iter(|| rust_324043c8f8976175(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_324043C8F8976175.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_324043c8f8976175(regime);
                    bencher.iter(|| reference_324043c8f8976175(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_43D9D35B58AAC0C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_43d9d35b58aac0c4(regime);
                    bencher.iter(|| native_43d9d35b58aac0c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_43D9D35B58AAC0C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43d9d35b58aac0c4(regime);
                    bencher.iter(|| rust_43d9d35b58aac0c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43D9D35B58AAC0C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43d9d35b58aac0c4(regime);
                    bencher.iter(|| reference_43d9d35b58aac0c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_790A8363EA1AEB89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_790a8363ea1aeb89(regime);
                    bencher.iter(|| native_790a8363ea1aeb89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_790A8363EA1AEB89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_790a8363ea1aeb89(regime);
                    bencher.iter(|| rust_790a8363ea1aeb89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_790A8363EA1AEB89.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_790a8363ea1aeb89(regime);
                    bencher.iter(|| reference_790a8363ea1aeb89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A8AEFB749BFB3D76.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a8aefb749bfb3d76(regime);
                    bencher.iter(|| native_a8aefb749bfb3d76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A8AEFB749BFB3D76.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a8aefb749bfb3d76(regime);
                    bencher.iter(|| rust_a8aefb749bfb3d76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A8AEFB749BFB3D76.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a8aefb749bfb3d76(regime);
                    bencher.iter(|| reference_a8aefb749bfb3d76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BB2E0C5585A3BA74.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bb2e0c5585a3ba74(regime);
                    bencher.iter(|| native_bb2e0c5585a3ba74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB2E0C5585A3BA74.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb2e0c5585a3ba74(regime);
                    bencher.iter(|| rust_bb2e0c5585a3ba74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB2E0C5585A3BA74.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb2e0c5585a3ba74(regime);
                    bencher.iter(|| reference_bb2e0c5585a3ba74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DFB8ED2782B9154E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dfb8ed2782b9154e(regime);
                    bencher.iter(|| native_dfb8ed2782b9154e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DFB8ED2782B9154E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dfb8ed2782b9154e(regime);
                    bencher.iter(|| rust_dfb8ed2782b9154e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DFB8ED2782B9154E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dfb8ed2782b9154e(regime);
                    bencher.iter(|| reference_dfb8ed2782b9154e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DAFD0256A3162903.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dafd0256a3162903(regime);
                    bencher.iter(|| native_dafd0256a3162903(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DAFD0256A3162903.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dafd0256a3162903(regime);
                    bencher.iter(|| rust_dafd0256a3162903(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DAFD0256A3162903.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dafd0256a3162903(regime);
                    bencher.iter(|| reference_dafd0256a3162903(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2BDA74E4C45E6EA8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2bda74e4c45e6ea8(regime);
                    bencher.iter(|| rust_2bda74e4c45e6ea8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2BDA74E4C45E6EA8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2bda74e4c45e6ea8(regime);
                    bencher.iter(|| reference_2bda74e4c45e6ea8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_41FEC94C31829833.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_41fec94c31829833(regime);
                    bencher.iter(|| native_41fec94c31829833(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41FEC94C31829833.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41fec94c31829833(regime);
                    bencher.iter(|| rust_41fec94c31829833(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41FEC94C31829833.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41fec94c31829833(regime);
                    bencher.iter(|| reference_41fec94c31829833(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3551BBF5C95970E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3551bbf5c95970e1(regime);
                    bencher.iter(|| rust_3551bbf5c95970e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3551BBF5C95970E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3551bbf5c95970e1(regime);
                    bencher.iter(|| reference_3551bbf5c95970e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_22CA70B577B53212.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_22ca70b577b53212(regime);
                    bencher.iter(|| native_22ca70b577b53212(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_22CA70B577B53212.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_22ca70b577b53212(regime);
                    bencher.iter(|| rust_22ca70b577b53212(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_22CA70B577B53212.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_22ca70b577b53212(regime);
                    bencher.iter(|| reference_22ca70b577b53212(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4E7BD1BA14510E66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4e7bd1ba14510e66(regime);
                    bencher.iter(|| native_4e7bd1ba14510e66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E7BD1BA14510E66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e7bd1ba14510e66(regime);
                    bencher.iter(|| rust_4e7bd1ba14510e66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E7BD1BA14510E66.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e7bd1ba14510e66(regime);
                    bencher.iter(|| reference_4e7bd1ba14510e66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DAB4CEB84BDF114A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dab4ceb84bdf114a(regime);
                    bencher.iter(|| native_dab4ceb84bdf114a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DAB4CEB84BDF114A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dab4ceb84bdf114a(regime);
                    bencher.iter(|| rust_dab4ceb84bdf114a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DAB4CEB84BDF114A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dab4ceb84bdf114a(regime);
                    bencher.iter(|| reference_dab4ceb84bdf114a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0DF7426EB9210B57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0df7426eb9210b57(regime);
                    bencher.iter(|| native_0df7426eb9210b57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0DF7426EB9210B57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0df7426eb9210b57(regime);
                    bencher.iter(|| rust_0df7426eb9210b57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0DF7426EB9210B57.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0df7426eb9210b57(regime);
                    bencher.iter(|| reference_0df7426eb9210b57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E98F5F62E65EDC08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e98f5f62e65edc08(regime);
                    bencher.iter(|| native_e98f5f62e65edc08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E98F5F62E65EDC08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e98f5f62e65edc08(regime);
                    bencher.iter(|| rust_e98f5f62e65edc08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E98F5F62E65EDC08.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e98f5f62e65edc08(regime);
                    bencher.iter(|| reference_e98f5f62e65edc08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DD48C6A52235CEA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dd48c6a52235cea3(regime);
                    bencher.iter(|| native_dd48c6a52235cea3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD48C6A52235CEA3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd48c6a52235cea3(regime);
                    bencher.iter(|| rust_dd48c6a52235cea3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD48C6A52235CEA3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd48c6a52235cea3(regime);
                    bencher.iter(|| reference_dd48c6a52235cea3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E2E5CFE1882C575D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e2e5cfe1882c575d(regime);
                    bencher.iter(|| native_e2e5cfe1882c575d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2E5CFE1882C575D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2e5cfe1882c575d(regime);
                    bencher.iter(|| rust_e2e5cfe1882c575d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2E5CFE1882C575D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2e5cfe1882c575d(regime);
                    bencher.iter(|| reference_e2e5cfe1882c575d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FAAD4A07D96B30A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_faad4a07d96b30a5(regime);
                    bencher.iter(|| native_faad4a07d96b30a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FAAD4A07D96B30A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_faad4a07d96b30a5(regime);
                    bencher.iter(|| rust_faad4a07d96b30a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FAAD4A07D96B30A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_faad4a07d96b30a5(regime);
                    bencher.iter(|| reference_faad4a07d96b30a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E3363934234757ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e3363934234757ed(regime);
                    bencher.iter(|| native_e3363934234757ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E3363934234757ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3363934234757ed(regime);
                    bencher.iter(|| rust_e3363934234757ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3363934234757ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3363934234757ed(regime);
                    bencher.iter(|| reference_e3363934234757ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EB7E3C4F27F05E8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eb7e3c4f27f05e8f(regime);
                    bencher.iter(|| native_eb7e3c4f27f05e8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB7E3C4F27F05E8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb7e3c4f27f05e8f(regime);
                    bencher.iter(|| rust_eb7e3c4f27f05e8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB7E3C4F27F05E8F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb7e3c4f27f05e8f(regime);
                    bencher.iter(|| reference_eb7e3c4f27f05e8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5E2FFFA175B98F8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e2fffa175b98f8f(regime);
                    bencher.iter(|| native_5e2fffa175b98f8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E2FFFA175B98F8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e2fffa175b98f8f(regime);
                    bencher.iter(|| rust_5e2fffa175b98f8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E2FFFA175B98F8F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e2fffa175b98f8f(regime);
                    bencher.iter(|| reference_5e2fffa175b98f8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_79A2CDA6648957E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_79a2cda6648957e3(regime);
                    bencher.iter(|| native_79a2cda6648957e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_79A2CDA6648957E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_79a2cda6648957e3(regime);
                    bencher.iter(|| rust_79a2cda6648957e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_79A2CDA6648957E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_79a2cda6648957e3(regime);
                    bencher.iter(|| reference_79a2cda6648957e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8E09AA85EB0A6E8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8e09aa85eb0a6e8f(regime);
                    bencher.iter(|| native_8e09aa85eb0a6e8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E09AA85EB0A6E8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e09aa85eb0a6e8f(regime);
                    bencher.iter(|| rust_8e09aa85eb0a6e8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E09AA85EB0A6E8F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e09aa85eb0a6e8f(regime);
                    bencher.iter(|| reference_8e09aa85eb0a6e8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9E61A554EA944EE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9e61a554ea944ee3(regime);
                    bencher.iter(|| native_9e61a554ea944ee3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E61A554EA944EE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e61a554ea944ee3(regime);
                    bencher.iter(|| rust_9e61a554ea944ee3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E61A554EA944EE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e61a554ea944ee3(regime);
                    bencher.iter(|| reference_9e61a554ea944ee3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D00826D88CE9AD97.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d00826d88ce9ad97(regime);
                    bencher.iter(|| native_d00826d88ce9ad97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D00826D88CE9AD97.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d00826d88ce9ad97(regime);
                    bencher.iter(|| rust_d00826d88ce9ad97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D00826D88CE9AD97.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d00826d88ce9ad97(regime);
                    bencher.iter(|| reference_d00826d88ce9ad97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E9B5A96468D9602F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e9b5a96468d9602f(regime);
                    bencher.iter(|| native_e9b5a96468d9602f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9B5A96468D9602F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9b5a96468d9602f(regime);
                    bencher.iter(|| rust_e9b5a96468d9602f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9B5A96468D9602F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9b5a96468d9602f(regime);
                    bencher.iter(|| reference_e9b5a96468d9602f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_827EA415694BAB86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_827ea415694bab86(regime);
                    bencher.iter(|| native_827ea415694bab86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_827EA415694BAB86.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_827ea415694bab86(regime);
                    bencher.iter(|| rust_827ea415694bab86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_827EA415694BAB86.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_827ea415694bab86(regime);
                    bencher.iter(|| reference_827ea415694bab86(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C24808F876EF9B2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c24808f876ef9b2e(regime);
                    bencher.iter(|| native_c24808f876ef9b2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C24808F876EF9B2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c24808f876ef9b2e(regime);
                    bencher.iter(|| rust_c24808f876ef9b2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C24808F876EF9B2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c24808f876ef9b2e(regime);
                    bencher.iter(|| reference_c24808f876ef9b2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A79B19CB771C29C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a79b19cb771c29c1(regime);
                    bencher.iter(|| native_a79b19cb771c29c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A79B19CB771C29C1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a79b19cb771c29c1(regime);
                    bencher.iter(|| rust_a79b19cb771c29c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A79B19CB771C29C1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a79b19cb771c29c1(regime);
                    bencher.iter(|| reference_a79b19cb771c29c1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A4936558A6415DD1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a4936558a6415dd1(regime);
                    bencher.iter(|| native_a4936558a6415dd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A4936558A6415DD1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a4936558a6415dd1(regime);
                    bencher.iter(|| rust_a4936558a6415dd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A4936558A6415DD1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a4936558a6415dd1(regime);
                    bencher.iter(|| reference_a4936558a6415dd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E2C6B70108076B1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e2c6b70108076b1e(regime);
                    bencher.iter(|| native_e2c6b70108076b1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2C6B70108076B1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2c6b70108076b1e(regime);
                    bencher.iter(|| rust_e2c6b70108076b1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2C6B70108076B1E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2c6b70108076b1e(regime);
                    bencher.iter(|| reference_e2c6b70108076b1e(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_1138FAC980CD75BC , RUST_1138FAC980CD75BC , REFERENCE_1138FAC980CD75BC , NATIVE_324043C8F8976175 , RUST_324043C8F8976175 , REFERENCE_324043C8F8976175 , NATIVE_43D9D35B58AAC0C4 , RUST_43D9D35B58AAC0C4 , REFERENCE_43D9D35B58AAC0C4 , NATIVE_790A8363EA1AEB89 , RUST_790A8363EA1AEB89 , REFERENCE_790A8363EA1AEB89 , NATIVE_A8AEFB749BFB3D76 , RUST_A8AEFB749BFB3D76 , REFERENCE_A8AEFB749BFB3D76 , NATIVE_BB2E0C5585A3BA74 , RUST_BB2E0C5585A3BA74 , REFERENCE_BB2E0C5585A3BA74 , NATIVE_DFB8ED2782B9154E , RUST_DFB8ED2782B9154E , REFERENCE_DFB8ED2782B9154E , NATIVE_DAFD0256A3162903 , RUST_DAFD0256A3162903 , REFERENCE_DAFD0256A3162903 , RUST_2BDA74E4C45E6EA8 , REFERENCE_2BDA74E4C45E6EA8 , NATIVE_41FEC94C31829833 , RUST_41FEC94C31829833 , REFERENCE_41FEC94C31829833 , RUST_3551BBF5C95970E1 , REFERENCE_3551BBF5C95970E1 , NATIVE_22CA70B577B53212 , RUST_22CA70B577B53212 , REFERENCE_22CA70B577B53212 , NATIVE_4E7BD1BA14510E66 , RUST_4E7BD1BA14510E66 , REFERENCE_4E7BD1BA14510E66 , NATIVE_DAB4CEB84BDF114A , RUST_DAB4CEB84BDF114A , REFERENCE_DAB4CEB84BDF114A , NATIVE_0DF7426EB9210B57 , RUST_0DF7426EB9210B57 , REFERENCE_0DF7426EB9210B57 , NATIVE_E98F5F62E65EDC08 , RUST_E98F5F62E65EDC08 , REFERENCE_E98F5F62E65EDC08 , NATIVE_DD48C6A52235CEA3 , RUST_DD48C6A52235CEA3 , REFERENCE_DD48C6A52235CEA3 , NATIVE_E2E5CFE1882C575D , RUST_E2E5CFE1882C575D , REFERENCE_E2E5CFE1882C575D , NATIVE_FAAD4A07D96B30A5 , RUST_FAAD4A07D96B30A5 , REFERENCE_FAAD4A07D96B30A5 , NATIVE_E3363934234757ED , RUST_E3363934234757ED , REFERENCE_E3363934234757ED , NATIVE_EB7E3C4F27F05E8F , RUST_EB7E3C4F27F05E8F , REFERENCE_EB7E3C4F27F05E8F , NATIVE_5E2FFFA175B98F8F , RUST_5E2FFFA175B98F8F , REFERENCE_5E2FFFA175B98F8F , NATIVE_79A2CDA6648957E3 , RUST_79A2CDA6648957E3 , REFERENCE_79A2CDA6648957E3 , NATIVE_8E09AA85EB0A6E8F , RUST_8E09AA85EB0A6E8F , REFERENCE_8E09AA85EB0A6E8F , NATIVE_9E61A554EA944EE3 , RUST_9E61A554EA944EE3 , REFERENCE_9E61A554EA944EE3 , NATIVE_D00826D88CE9AD97 , RUST_D00826D88CE9AD97 , REFERENCE_D00826D88CE9AD97 , NATIVE_E9B5A96468D9602F , RUST_E9B5A96468D9602F , REFERENCE_E9B5A96468D9602F , NATIVE_827EA415694BAB86 , RUST_827EA415694BAB86 , REFERENCE_827EA415694BAB86 , NATIVE_C24808F876EF9B2E , RUST_C24808F876EF9B2E , REFERENCE_C24808F876EF9B2E , NATIVE_A79B19CB771C29C1 , RUST_A79B19CB771C29C1 , REFERENCE_A79B19CB771C29C1 , NATIVE_A4936558A6415DD1 , RUST_A4936558A6415DD1 , REFERENCE_A4936558A6415DD1 , NATIVE_E2C6B70108076B1E , RUST_E2C6B70108076B1E , REFERENCE_E2C6B70108076B1E] , } , } ,);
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
