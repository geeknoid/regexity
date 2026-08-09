//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_repeat_unicode_002";
regexity::regex!(Native0, "\\d+ .+", dialect = Java);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\d+ .+", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\S+\\(.+\\)", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\S+\\(.+\\)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, ".+/jenkins-test-harness-.+[.]jar", dialect = Java);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, ".+/jenkins-test-harness-.+[.]jar", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, ".+/build/classes/[^/]+/main/", dialect = Java);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, ".+/build/classes/[^/]+/main/", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, ".+/build/classes/[^/]+/test/", dialect = Java);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, ".+/build/classes/[^/]+/test/", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, ".+@tmp/.*", dialect = Java);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, ".+@tmp/.*", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    ".+\\(\\s*\\S+\\s+(\\d+)\\.(\\d+)[\\.]?(\\d)?.*\\s*\\)\\s*.*\\s*",
    dialect = Java
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    ".+\\(\\s*\\S+\\s+(\\d+)\\.(\\d+)[\\.]?(\\d)?.*\\s*\\)\\s*.*\\s*",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "-{4,}\\s*", dialect = Java);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "-{4,}\\s*", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\[+L(.*);", dialect = Java);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\[+L(.*);", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "[ \t]*#.*", dialect = Java);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "[ \t]*#.*", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\\s*([a-zA-Z][a-zA-Z\\d+-.]*)\\s*=\\s*(\\d+)\\s*",
    dialect = Java
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "\\s*([a-zA-Z][a-zA-Z\\d+-.]*)\\s*=\\s*(\\d+)\\s*",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "[^YM]*[DT].*", dialect = Java);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "[^YM]*[DT].*", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\s*[,\n]\\s*", dialect = Java);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\s*[,\n]\\s*", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, ".*[\\\\/]\\.\\.[\\\\/].*", dialect = Java);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, ".*[\\\\/]\\.\\.[\\\\/].*", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    ".*[\"']websocket[\"']\\s*:\\s*false.*",
    dialect = Java
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    ".*[\"']websocket[\"']\\s*:\\s*false.*",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, ".*\\s+.*", dialect = Java);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, ".*\\s+.*", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, ".*_([0-9]+)", dialect = Java);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, ".*_([0-9]+)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, ".*/realms/([^/]+).*", dialect = Java);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, ".*/realms/([^/]+).*", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    ".*ERROR CODE ([0-9A-F]*) - ([0-9A-F]*).*",
    dialect = Java
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    ".*ERROR CODE ([0-9A-F]*) - ([0-9A-F]*).*",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    ".*AcceptSecurityContext error, data ([0-9a-f]*), v.*",
    dialect = Java
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    ".*AcceptSecurityContext error, data ([0-9a-f]*), v.*",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    ".*You have local changes to '(.*)'; cannot switch branches.*",
    dialect = Java
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    ".*You have local changes to '(.*)'; cannot switch branches.*",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    ".*Your local changes to '(.*)' would be overwritten by merge.*",
    dialect = Java
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    ".*Your local changes to '(.*)' would be overwritten by merge.*",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    ".*Entry '(.*)' would be overwritten by merge.*",
    dialect = Java
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    ".*Entry '(.*)' would be overwritten by merge.*",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "(?s).*/\\* stats start \\*/\\nstats = (.*);\\n/\\* stats end \\*/.*",
    dialect = Java
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "(?s).*/\\* stats start \\*/\\nstats = (.*);\\n/\\* stats end \\*/.*",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    ".*Untracked working tree file '(.*)' would be overwritten by.*",
    dialect = Java
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    ".*Untracked working tree file '(.*)' would be overwritten by.*",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    ".*Entry '(.*)' not uptodate. Cannot merge.*",
    dialect = Java
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    ".*Entry '(.*)' not uptodate. Cannot merge.*",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, ".*\\.xml", dialect = Java);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, ".*\\.xml", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "[^/]*\\.parquet", dialect = Java);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "[^/]*\\.parquet", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "[^/]*\\.json", dialect = Java);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "[^/]*\\.json", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\s*\\) =", dialect = Java);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\s*\\) =", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\s*at", dialect = Java);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\s*at", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, ".*\\.\\.[\\\\/].*", dialect = Java);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, ".*\\.\\.[\\\\/].*", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 8012usize,
        id: "e1d2ee1a37e0d939",
        pattern: "\\d+ .+",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/scheduler/CronTab.java",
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
        index: 7299usize,
        id: "0a17f7fd739ab18d",
        pattern: "\\S+\\(.+\\)",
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
        index: 3534usize,
        id: "18e23d3a5c3d8078",
        pattern: ".+/jenkins-test-harness-.+[.]jar",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/jenkins/security/ClassFilterImpl.java",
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
        index: 3531usize,
        id: "99b88ef0613d41aa",
        pattern: ".+/build/classes/[^/]+/main/",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/jenkins/security/ClassFilterImpl.java",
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
        index: 3532usize,
        id: "dc33d1657035c69d",
        pattern: ".+/build/classes/[^/]+/test/",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/jenkins/security/ClassFilterImpl.java",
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
        index: 3542usize,
        id: "a73a968bb18309d0",
        pattern: ".+@tmp/.*",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/model/DirectoryBrowserSupport.java",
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
        index: 3544usize,
        id: "c10bbb76e504fd24",
        pattern: ".+\\(\\s*\\S+\\s+(\\d+)\\.(\\d+)[\\.]?(\\d)?.*\\s*\\)\\s*.*\\s*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/hg4idea/src/org/zmlx/hg4idea/util/HgVersion.java",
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
        index: 3412usize,
        id: "209ff2bf788356e1",
        pattern: "-{4,}\\s*",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/build-tools-internal/src/main/java/org/elasticsearch/gradle/internal/doc/AsciidocSnippetParser.java",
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
        index: 7371usize,
        id: "8779f97b28506311",
        pattern: "\\[+L(.*);",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.jdeps/share/classes/com/sun/tools/jdeprscan/scan/Scan.java",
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
        index: 5282usize,
        id: "f7c11d8738cc6c8b",
        pattern: "[ \t]*#.*",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/make/jdk/src/classes/build/tools/cldrconverter/CLDRConverter.java",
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
        index: 8206usize,
        id: "5f3cfe9b9f7b5d79",
        pattern: "\\s*([a-zA-Z][a-zA-Z\\d+-.]*)\\s*=\\s*(\\d+)\\s*",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/saml-core/src/main/java/org/keycloak/saml/validators/DestinationValidator.java",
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
        index: 5957usize,
        id: "11c6ecd13036145d",
        pattern: "[^YM]*[DT].*",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.xml/share/classes/javax/xml/datatype/DatatypeFactory.java",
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
        index: 8240usize,
        id: "de607e38b5c3df91",
        pattern: "\\s*[,\n]\\s*",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/util/StringUtils.java",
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
        index: 3478usize,
        id: "d55048826e74e6d7",
        pattern: ".*[\\\\/]\\.\\.[\\\\/].*",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/model/FileParameterValue.java",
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
        index: 3472usize,
        id: "a69210ac3f30ef1f",
        pattern: ".*[\"']websocket[\"']\\s*:\\s*false.*",
        engine: "Java Pattern",
        url: "https://github.com/spring-projects/spring-framework/blob/b28569119fe7193adb4035d156b00b701c810a89/spring-websocket/src/main/java/org/springframework/web/socket/sockjs/client/SockJsClient.java",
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
        index: 3504usize,
        id: "8eb8c424c76a57d1",
        pattern: ".*\\s+.*",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.compiler/share/classes/com/sun/tools/javac/main/Main.java",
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
        index: 3506usize,
        id: "5aa03c0d8c7770ce",
        pattern: ".*_([0-9]+)",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-tools/hadoop-rumen/src/main/java/org/apache/hadoop/tools/rumen/HadoopLogsAnalyzer.java",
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
        index: 3442usize,
        id: "211b976a49999444",
        pattern: ".*/realms/([^/]+).*",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/services/src/main/java/org/keycloak/services/error/KeycloakErrorHandler.java",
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
        index: 3455usize,
        id: "cbde9751ad0eb0a9",
        pattern: ".*ERROR CODE ([0-9A-F]*) - ([0-9A-F]*).*",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/federation/ldap/src/main/java/org/keycloak/storage/ldap/mappers/msad/MSADUserAccountControlStorageMapper.java",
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
        index: 3452usize,
        id: "e2eecaa1b8051893",
        pattern: ".*AcceptSecurityContext error, data ([0-9a-f]*), v.*",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/federation/ldap/src/main/java/org/keycloak/storage/ldap/mappers/msadlds/MSADLDSUserAccountControlStorageMapper.java",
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
        index: 3469usize,
        id: "08ea743c3cda362c",
        pattern: ".*You have local changes to '(.*)'; cannot switch branches.*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/git4idea/backend/src/commands/GitLocalChangesWouldBeOverwrittenDetector.java",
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
        index: 3470usize,
        id: "29d8f0a2452f4ac8",
        pattern: ".*Your local changes to '(.*)' would be overwritten by merge.*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/git4idea/backend/src/commands/GitLocalChangesWouldBeOverwrittenDetector.java",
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
        index: 3457usize,
        id: "5a95756d296fd706",
        pattern: ".*Entry '(.*)' would be overwritten by merge.*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/git4idea/backend/src/commands/GitLocalChangesWouldBeOverwrittenDetector.java",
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
        index: 1716usize,
        id: "5f04b1f23733838d",
        pattern: "(?s).*/\\* stats start \\*/\\nstats = (.*);\\n/\\* stats end \\*/.*",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/tools/stress/src/org/apache/cassandra/stress/StressGraph.java",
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
        index: 3468usize,
        id: "73f67e70cbe4ded0",
        pattern: ".*Untracked working tree file '(.*)' would be overwritten by.*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/git4idea/backend/src/commands/GitUntrackedFilesOverwrittenByOperationDetector.java",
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
        index: 3456usize,
        id: "e9e1a5d90ff503d8",
        pattern: ".*Entry '(.*)' not uptodate. Cannot merge.*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/git4idea/backend/src/commands/GitLocalChangesWouldBeOverwrittenDetector.java",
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
        index: 3498usize,
        id: "20be64b3c5548ca0",
        pattern: ".*\\.xml",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/meta/XmlMetaReader.java",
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
        index: 5897usize,
        id: "85e42329190d350c",
        pattern: "[^/]*\\.parquet",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/esql-datasource-gcs/src/javaRestTest/java/org/elasticsearch/xpack/esql/qa/gcs/GcsGlobDiscoveryIT.java",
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
        index: 5896usize,
        id: "d77a3521340377ee",
        pattern: "[^/]*\\.json",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/esql-datasource-gcs/src/javaRestTest/java/org/elasticsearch/xpack/esql/qa/gcs/GcsGlobDiscoveryIT.java",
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
        index: 8257usize,
        id: "db68262b4be690f6",
        pattern: "\\s*\\) =",
        engine: "Kotlin Regex (Java Pattern)",
        url: "https://github.com/pinterest/ktlint/blob/c0e93fbf5a677bd563098de21f8d2f2228e86050/ktlint-ruleset-standard/src/main/kotlin/io/github/ktlint/core/ruleset/standard/rules/FunctionSignatureRule.kt",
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
        index: 8275usize,
        id: "e4a6084b780ce2f3",
        pattern: "\\s*at",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/threadDumpParser/src/com/intellij/threadDumpParser/ThreadDumpParser.java",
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
        index: 3491usize,
        id: "6efcca2716278062",
        pattern: ".*\\.\\.[\\\\/].*",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/model/labels/LabelAtom.java",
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
    fn setup_native_e1d2ee1a37e0d939(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_E1D2EE1A37E0D939, GROUP_NAME, "count_java_d_e1d2ee1a37e0d939")]
    #[bench::empty(args = (0usize), setup = setup_native_e1d2ee1a37e0d939)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e1d2ee1a37e0d939)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e1d2ee1a37e0d939)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e1d2ee1a37e0d939)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e1d2ee1a37e0d939)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e1d2ee1a37e0d939)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e1d2ee1a37e0d939)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e1d2ee1a37e0d939)]
    #[bench::space_run(args = (8usize), setup = setup_native_e1d2ee1a37e0d939)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e1d2ee1a37e0d939)]
    #[bench::alternating(args = (10usize), setup = setup_native_e1d2ee1a37e0d939)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e1d2ee1a37e0d939)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e1d2ee1a37e0d939)]
    fn native_e1d2ee1a37e0d939(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e1d2ee1a37e0d939"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1d2ee1a37e0d939(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E1D2EE1A37E0D939, GROUP_NAME, "count_rust_d_e1d2ee1a37e0d939")]
    #[bench::empty(args = (0usize), setup = setup_rust_e1d2ee1a37e0d939)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1d2ee1a37e0d939)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1d2ee1a37e0d939)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1d2ee1a37e0d939)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1d2ee1a37e0d939)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1d2ee1a37e0d939)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1d2ee1a37e0d939)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1d2ee1a37e0d939)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1d2ee1a37e0d939)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1d2ee1a37e0d939)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1d2ee1a37e0d939)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1d2ee1a37e0d939)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1d2ee1a37e0d939)]
    fn rust_e1d2ee1a37e0d939(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1d2ee1a37e0d939"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1d2ee1a37e0d939(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1D2EE1A37E0D939,
        GROUP_NAME,
        "count_rust_d_e1d2ee1a37e0d939"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1d2ee1a37e0d939)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1d2ee1a37e0d939)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1d2ee1a37e0d939)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1d2ee1a37e0d939)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1d2ee1a37e0d939)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1d2ee1a37e0d939)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1d2ee1a37e0d939)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1d2ee1a37e0d939)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1d2ee1a37e0d939)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1d2ee1a37e0d939)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1d2ee1a37e0d939)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1d2ee1a37e0d939)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1d2ee1a37e0d939)]
    fn reference_e1d2ee1a37e0d939(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1d2ee1a37e0d939"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0a17f7fd739ab18d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_0A17F7FD739AB18D, GROUP_NAME, "count_java_s_0a17f7fd739ab18d")]
    #[bench::empty(args = (0usize), setup = setup_native_0a17f7fd739ab18d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0a17f7fd739ab18d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0a17f7fd739ab18d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0a17f7fd739ab18d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0a17f7fd739ab18d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0a17f7fd739ab18d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0a17f7fd739ab18d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0a17f7fd739ab18d)]
    #[bench::space_run(args = (8usize), setup = setup_native_0a17f7fd739ab18d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0a17f7fd739ab18d)]
    #[bench::alternating(args = (10usize), setup = setup_native_0a17f7fd739ab18d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0a17f7fd739ab18d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0a17f7fd739ab18d)]
    fn native_0a17f7fd739ab18d(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0a17f7fd739ab18d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a17f7fd739ab18d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0A17F7FD739AB18D, GROUP_NAME, "count_rust_s_0a17f7fd739ab18d")]
    #[bench::empty(args = (0usize), setup = setup_rust_0a17f7fd739ab18d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a17f7fd739ab18d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a17f7fd739ab18d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a17f7fd739ab18d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a17f7fd739ab18d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a17f7fd739ab18d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a17f7fd739ab18d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a17f7fd739ab18d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a17f7fd739ab18d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a17f7fd739ab18d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a17f7fd739ab18d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a17f7fd739ab18d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a17f7fd739ab18d)]
    fn rust_0a17f7fd739ab18d(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a17f7fd739ab18d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a17f7fd739ab18d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A17F7FD739AB18D,
        GROUP_NAME,
        "count_rust_s_0a17f7fd739ab18d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a17f7fd739ab18d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a17f7fd739ab18d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a17f7fd739ab18d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a17f7fd739ab18d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a17f7fd739ab18d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a17f7fd739ab18d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a17f7fd739ab18d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a17f7fd739ab18d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a17f7fd739ab18d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a17f7fd739ab18d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a17f7fd739ab18d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a17f7fd739ab18d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a17f7fd739ab18d)]
    fn reference_0a17f7fd739ab18d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a17f7fd739ab18d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_18e23d3a5c3d8078(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_18E23D3A5C3D8078,
        GROUP_NAME,
        "count_java_jenkins_test_harness_jar_18e23d3a5c3d8078"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_18e23d3a5c3d8078)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_18e23d3a5c3d8078)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_18e23d3a5c3d8078)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_18e23d3a5c3d8078)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_18e23d3a5c3d8078)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_18e23d3a5c3d8078)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_18e23d3a5c3d8078)]
    #[bench::zero_run(args = (7usize), setup = setup_native_18e23d3a5c3d8078)]
    #[bench::space_run(args = (8usize), setup = setup_native_18e23d3a5c3d8078)]
    #[bench::newline_run(args = (9usize), setup = setup_native_18e23d3a5c3d8078)]
    #[bench::alternating(args = (10usize), setup = setup_native_18e23d3a5c3d8078)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_18e23d3a5c3d8078)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_18e23d3a5c3d8078)]
    fn native_18e23d3a5c3d8078(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_18e23d3a5c3d8078"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18e23d3a5c3d8078(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_18E23D3A5C3D8078,
        GROUP_NAME,
        "count_rust_jenkins_test_harness_jar_18e23d3a5c3d8078"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_18e23d3a5c3d8078)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18e23d3a5c3d8078)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18e23d3a5c3d8078)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18e23d3a5c3d8078)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18e23d3a5c3d8078)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18e23d3a5c3d8078)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18e23d3a5c3d8078)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18e23d3a5c3d8078)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18e23d3a5c3d8078)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18e23d3a5c3d8078)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18e23d3a5c3d8078)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18e23d3a5c3d8078)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18e23d3a5c3d8078)]
    fn rust_18e23d3a5c3d8078(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18e23d3a5c3d8078"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18e23d3a5c3d8078(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18E23D3A5C3D8078,
        GROUP_NAME,
        "count_rust_jenkins_test_harness_jar_18e23d3a5c3d8078"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18e23d3a5c3d8078)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18e23d3a5c3d8078)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18e23d3a5c3d8078)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18e23d3a5c3d8078)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18e23d3a5c3d8078)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18e23d3a5c3d8078)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18e23d3a5c3d8078)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18e23d3a5c3d8078)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18e23d3a5c3d8078)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18e23d3a5c3d8078)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18e23d3a5c3d8078)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18e23d3a5c3d8078)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18e23d3a5c3d8078)]
    fn reference_18e23d3a5c3d8078(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18e23d3a5c3d8078"
        );
        std::hint::black_box(result)
    }
    fn setup_native_99b88ef0613d41aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_99B88EF0613D41AA,
        GROUP_NAME,
        "count_java_build_classes_main_99b88ef0613d41aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_99b88ef0613d41aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_99b88ef0613d41aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_99b88ef0613d41aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_99b88ef0613d41aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_99b88ef0613d41aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_99b88ef0613d41aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_99b88ef0613d41aa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_99b88ef0613d41aa)]
    #[bench::space_run(args = (8usize), setup = setup_native_99b88ef0613d41aa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_99b88ef0613d41aa)]
    #[bench::alternating(args = (10usize), setup = setup_native_99b88ef0613d41aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_99b88ef0613d41aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_99b88ef0613d41aa)]
    fn native_99b88ef0613d41aa(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_99b88ef0613d41aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99b88ef0613d41aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_99B88EF0613D41AA,
        GROUP_NAME,
        "count_rust_build_classes_main_99b88ef0613d41aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_99b88ef0613d41aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99b88ef0613d41aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99b88ef0613d41aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99b88ef0613d41aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99b88ef0613d41aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99b88ef0613d41aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99b88ef0613d41aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99b88ef0613d41aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99b88ef0613d41aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99b88ef0613d41aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99b88ef0613d41aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99b88ef0613d41aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99b88ef0613d41aa)]
    fn rust_99b88ef0613d41aa(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99b88ef0613d41aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99b88ef0613d41aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99B88EF0613D41AA,
        GROUP_NAME,
        "count_rust_build_classes_main_99b88ef0613d41aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99b88ef0613d41aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99b88ef0613d41aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99b88ef0613d41aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99b88ef0613d41aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99b88ef0613d41aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99b88ef0613d41aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99b88ef0613d41aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99b88ef0613d41aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99b88ef0613d41aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99b88ef0613d41aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99b88ef0613d41aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99b88ef0613d41aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99b88ef0613d41aa)]
    fn reference_99b88ef0613d41aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99b88ef0613d41aa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dc33d1657035c69d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DC33D1657035C69D,
        GROUP_NAME,
        "count_java_build_classes_test_dc33d1657035c69d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dc33d1657035c69d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dc33d1657035c69d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dc33d1657035c69d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dc33d1657035c69d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dc33d1657035c69d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dc33d1657035c69d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dc33d1657035c69d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dc33d1657035c69d)]
    #[bench::space_run(args = (8usize), setup = setup_native_dc33d1657035c69d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dc33d1657035c69d)]
    #[bench::alternating(args = (10usize), setup = setup_native_dc33d1657035c69d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dc33d1657035c69d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dc33d1657035c69d)]
    fn native_dc33d1657035c69d(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dc33d1657035c69d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dc33d1657035c69d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DC33D1657035C69D,
        GROUP_NAME,
        "count_rust_build_classes_test_dc33d1657035c69d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dc33d1657035c69d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dc33d1657035c69d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dc33d1657035c69d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dc33d1657035c69d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dc33d1657035c69d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dc33d1657035c69d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dc33d1657035c69d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dc33d1657035c69d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dc33d1657035c69d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dc33d1657035c69d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dc33d1657035c69d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dc33d1657035c69d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dc33d1657035c69d)]
    fn rust_dc33d1657035c69d(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dc33d1657035c69d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc33d1657035c69d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC33D1657035C69D,
        GROUP_NAME,
        "count_rust_build_classes_test_dc33d1657035c69d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc33d1657035c69d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc33d1657035c69d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc33d1657035c69d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc33d1657035c69d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc33d1657035c69d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc33d1657035c69d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc33d1657035c69d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc33d1657035c69d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc33d1657035c69d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc33d1657035c69d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc33d1657035c69d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc33d1657035c69d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc33d1657035c69d)]
    fn reference_dc33d1657035c69d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc33d1657035c69d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a73a968bb18309d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_A73A968BB18309D0, GROUP_NAME, "count_java_tmp_a73a968bb18309d0")]
    #[bench::empty(args = (0usize), setup = setup_native_a73a968bb18309d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a73a968bb18309d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a73a968bb18309d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a73a968bb18309d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a73a968bb18309d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a73a968bb18309d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a73a968bb18309d0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a73a968bb18309d0)]
    #[bench::space_run(args = (8usize), setup = setup_native_a73a968bb18309d0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a73a968bb18309d0)]
    #[bench::alternating(args = (10usize), setup = setup_native_a73a968bb18309d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a73a968bb18309d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a73a968bb18309d0)]
    fn native_a73a968bb18309d0(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a73a968bb18309d0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a73a968bb18309d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A73A968BB18309D0, GROUP_NAME, "count_rust_tmp_a73a968bb18309d0")]
    #[bench::empty(args = (0usize), setup = setup_rust_a73a968bb18309d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a73a968bb18309d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a73a968bb18309d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a73a968bb18309d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a73a968bb18309d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a73a968bb18309d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a73a968bb18309d0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a73a968bb18309d0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a73a968bb18309d0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a73a968bb18309d0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a73a968bb18309d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a73a968bb18309d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a73a968bb18309d0)]
    fn rust_a73a968bb18309d0(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a73a968bb18309d0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a73a968bb18309d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A73A968BB18309D0,
        GROUP_NAME,
        "count_rust_tmp_a73a968bb18309d0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a73a968bb18309d0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a73a968bb18309d0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a73a968bb18309d0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a73a968bb18309d0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a73a968bb18309d0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a73a968bb18309d0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a73a968bb18309d0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a73a968bb18309d0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a73a968bb18309d0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a73a968bb18309d0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a73a968bb18309d0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a73a968bb18309d0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a73a968bb18309d0)]
    fn reference_a73a968bb18309d0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a73a968bb18309d0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c10bbb76e504fd24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C10BBB76E504FD24,
        GROUP_NAME,
        "count_java_s_s_s_d_c10bbb76e504fd24"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c10bbb76e504fd24)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c10bbb76e504fd24)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c10bbb76e504fd24)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c10bbb76e504fd24)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c10bbb76e504fd24)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c10bbb76e504fd24)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c10bbb76e504fd24)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c10bbb76e504fd24)]
    #[bench::space_run(args = (8usize), setup = setup_native_c10bbb76e504fd24)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c10bbb76e504fd24)]
    #[bench::alternating(args = (10usize), setup = setup_native_c10bbb76e504fd24)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c10bbb76e504fd24)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c10bbb76e504fd24)]
    fn native_c10bbb76e504fd24(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c10bbb76e504fd24"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c10bbb76e504fd24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C10BBB76E504FD24,
        GROUP_NAME,
        "count_rust_s_s_s_d_c10bbb76e504fd24"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c10bbb76e504fd24)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c10bbb76e504fd24)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c10bbb76e504fd24)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c10bbb76e504fd24)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c10bbb76e504fd24)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c10bbb76e504fd24)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c10bbb76e504fd24)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c10bbb76e504fd24)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c10bbb76e504fd24)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c10bbb76e504fd24)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c10bbb76e504fd24)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c10bbb76e504fd24)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c10bbb76e504fd24)]
    fn rust_c10bbb76e504fd24(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c10bbb76e504fd24"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c10bbb76e504fd24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C10BBB76E504FD24,
        GROUP_NAME,
        "count_rust_s_s_s_d_c10bbb76e504fd24"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c10bbb76e504fd24)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c10bbb76e504fd24)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c10bbb76e504fd24)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c10bbb76e504fd24)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c10bbb76e504fd24)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c10bbb76e504fd24)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c10bbb76e504fd24)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c10bbb76e504fd24)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c10bbb76e504fd24)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c10bbb76e504fd24)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c10bbb76e504fd24)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c10bbb76e504fd24)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c10bbb76e504fd24)]
    fn reference_c10bbb76e504fd24(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c10bbb76e504fd24"
        );
        std::hint::black_box(result)
    }
    fn setup_native_209ff2bf788356e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_209FF2BF788356E1, GROUP_NAME, "count_java_4_s_209ff2bf788356e1")]
    #[bench::empty(args = (0usize), setup = setup_native_209ff2bf788356e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_209ff2bf788356e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_209ff2bf788356e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_209ff2bf788356e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_209ff2bf788356e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_209ff2bf788356e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_209ff2bf788356e1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_209ff2bf788356e1)]
    #[bench::space_run(args = (8usize), setup = setup_native_209ff2bf788356e1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_209ff2bf788356e1)]
    #[bench::alternating(args = (10usize), setup = setup_native_209ff2bf788356e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_209ff2bf788356e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_209ff2bf788356e1)]
    fn native_209ff2bf788356e1(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_209ff2bf788356e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_209ff2bf788356e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_209FF2BF788356E1, GROUP_NAME, "count_rust_4_s_209ff2bf788356e1")]
    #[bench::empty(args = (0usize), setup = setup_rust_209ff2bf788356e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_209ff2bf788356e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_209ff2bf788356e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_209ff2bf788356e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_209ff2bf788356e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_209ff2bf788356e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_209ff2bf788356e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_209ff2bf788356e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_209ff2bf788356e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_209ff2bf788356e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_209ff2bf788356e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_209ff2bf788356e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_209ff2bf788356e1)]
    fn rust_209ff2bf788356e1(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_209ff2bf788356e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_209ff2bf788356e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_209FF2BF788356E1,
        GROUP_NAME,
        "count_rust_4_s_209ff2bf788356e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_209ff2bf788356e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_209ff2bf788356e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_209ff2bf788356e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_209ff2bf788356e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_209ff2bf788356e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_209ff2bf788356e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_209ff2bf788356e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_209ff2bf788356e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_209ff2bf788356e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_209ff2bf788356e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_209ff2bf788356e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_209ff2bf788356e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_209ff2bf788356e1)]
    fn reference_209ff2bf788356e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_209ff2bf788356e1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8779f97b28506311(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_8779F97B28506311, GROUP_NAME, "count_java_l_8779f97b28506311")]
    #[bench::empty(args = (0usize), setup = setup_native_8779f97b28506311)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8779f97b28506311)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8779f97b28506311)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8779f97b28506311)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8779f97b28506311)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8779f97b28506311)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8779f97b28506311)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8779f97b28506311)]
    #[bench::space_run(args = (8usize), setup = setup_native_8779f97b28506311)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8779f97b28506311)]
    #[bench::alternating(args = (10usize), setup = setup_native_8779f97b28506311)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8779f97b28506311)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8779f97b28506311)]
    fn native_8779f97b28506311(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8779f97b28506311"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8779f97b28506311(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8779F97B28506311, GROUP_NAME, "count_rust_l_8779f97b28506311")]
    #[bench::empty(args = (0usize), setup = setup_rust_8779f97b28506311)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8779f97b28506311)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8779f97b28506311)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8779f97b28506311)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8779f97b28506311)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8779f97b28506311)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8779f97b28506311)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8779f97b28506311)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8779f97b28506311)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8779f97b28506311)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8779f97b28506311)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8779f97b28506311)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8779f97b28506311)]
    fn rust_8779f97b28506311(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8779f97b28506311"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8779f97b28506311(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8779F97B28506311,
        GROUP_NAME,
        "count_rust_l_8779f97b28506311"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8779f97b28506311)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8779f97b28506311)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8779f97b28506311)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8779f97b28506311)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8779f97b28506311)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8779f97b28506311)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8779f97b28506311)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8779f97b28506311)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8779f97b28506311)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8779f97b28506311)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8779f97b28506311)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8779f97b28506311)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8779f97b28506311)]
    fn reference_8779f97b28506311(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8779f97b28506311"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f7c11d8738cc6c8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F7C11D8738CC6C8B,
        GROUP_NAME,
        "count_java_pattern_f7c11d8738cc6c8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f7c11d8738cc6c8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f7c11d8738cc6c8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f7c11d8738cc6c8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f7c11d8738cc6c8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f7c11d8738cc6c8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f7c11d8738cc6c8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f7c11d8738cc6c8b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f7c11d8738cc6c8b)]
    #[bench::space_run(args = (8usize), setup = setup_native_f7c11d8738cc6c8b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f7c11d8738cc6c8b)]
    #[bench::alternating(args = (10usize), setup = setup_native_f7c11d8738cc6c8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f7c11d8738cc6c8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f7c11d8738cc6c8b)]
    fn native_f7c11d8738cc6c8b(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f7c11d8738cc6c8b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7c11d8738cc6c8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7C11D8738CC6C8B,
        GROUP_NAME,
        "count_rust_pattern_f7c11d8738cc6c8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7c11d8738cc6c8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7c11d8738cc6c8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7c11d8738cc6c8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7c11d8738cc6c8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7c11d8738cc6c8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7c11d8738cc6c8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7c11d8738cc6c8b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7c11d8738cc6c8b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7c11d8738cc6c8b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7c11d8738cc6c8b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7c11d8738cc6c8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7c11d8738cc6c8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7c11d8738cc6c8b)]
    fn rust_f7c11d8738cc6c8b(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7c11d8738cc6c8b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7c11d8738cc6c8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7C11D8738CC6C8B,
        GROUP_NAME,
        "count_rust_pattern_f7c11d8738cc6c8b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7c11d8738cc6c8b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7c11d8738cc6c8b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7c11d8738cc6c8b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7c11d8738cc6c8b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7c11d8738cc6c8b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7c11d8738cc6c8b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7c11d8738cc6c8b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7c11d8738cc6c8b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7c11d8738cc6c8b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7c11d8738cc6c8b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7c11d8738cc6c8b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7c11d8738cc6c8b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7c11d8738cc6c8b)]
    fn reference_f7c11d8738cc6c8b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7c11d8738cc6c8b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5f3cfe9b9f7b5d79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5F3CFE9B9F7B5D79,
        GROUP_NAME,
        "count_java_s_a_za_z_5f3cfe9b9f7b5d79"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5f3cfe9b9f7b5d79)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5f3cfe9b9f7b5d79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5f3cfe9b9f7b5d79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5f3cfe9b9f7b5d79)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5f3cfe9b9f7b5d79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5f3cfe9b9f7b5d79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5f3cfe9b9f7b5d79)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5f3cfe9b9f7b5d79)]
    #[bench::space_run(args = (8usize), setup = setup_native_5f3cfe9b9f7b5d79)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5f3cfe9b9f7b5d79)]
    #[bench::alternating(args = (10usize), setup = setup_native_5f3cfe9b9f7b5d79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5f3cfe9b9f7b5d79)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5f3cfe9b9f7b5d79)]
    fn native_5f3cfe9b9f7b5d79(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5f3cfe9b9f7b5d79"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f3cfe9b9f7b5d79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F3CFE9B9F7B5D79,
        GROUP_NAME,
        "count_rust_s_a_za_z_5f3cfe9b9f7b5d79"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f3cfe9b9f7b5d79)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f3cfe9b9f7b5d79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f3cfe9b9f7b5d79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f3cfe9b9f7b5d79)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f3cfe9b9f7b5d79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f3cfe9b9f7b5d79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f3cfe9b9f7b5d79)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f3cfe9b9f7b5d79)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f3cfe9b9f7b5d79)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f3cfe9b9f7b5d79)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f3cfe9b9f7b5d79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f3cfe9b9f7b5d79)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f3cfe9b9f7b5d79)]
    fn rust_5f3cfe9b9f7b5d79(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f3cfe9b9f7b5d79"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f3cfe9b9f7b5d79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F3CFE9B9F7B5D79,
        GROUP_NAME,
        "count_rust_s_a_za_z_5f3cfe9b9f7b5d79"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f3cfe9b9f7b5d79)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f3cfe9b9f7b5d79)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f3cfe9b9f7b5d79)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f3cfe9b9f7b5d79)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f3cfe9b9f7b5d79)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f3cfe9b9f7b5d79)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f3cfe9b9f7b5d79)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f3cfe9b9f7b5d79)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f3cfe9b9f7b5d79)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f3cfe9b9f7b5d79)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f3cfe9b9f7b5d79)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f3cfe9b9f7b5d79)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f3cfe9b9f7b5d79)]
    fn reference_5f3cfe9b9f7b5d79(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f3cfe9b9f7b5d79"
        );
        std::hint::black_box(result)
    }
    fn setup_native_11c6ecd13036145d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_11C6ECD13036145D,
        GROUP_NAME,
        "count_java_ym_dt_11c6ecd13036145d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_11c6ecd13036145d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_11c6ecd13036145d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_11c6ecd13036145d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_11c6ecd13036145d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_11c6ecd13036145d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_11c6ecd13036145d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_11c6ecd13036145d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_11c6ecd13036145d)]
    #[bench::space_run(args = (8usize), setup = setup_native_11c6ecd13036145d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_11c6ecd13036145d)]
    #[bench::alternating(args = (10usize), setup = setup_native_11c6ecd13036145d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_11c6ecd13036145d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_11c6ecd13036145d)]
    fn native_11c6ecd13036145d(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_11c6ecd13036145d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_11c6ecd13036145d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_11C6ECD13036145D, GROUP_NAME, "count_rust_ym_dt_11c6ecd13036145d")]
    #[bench::empty(args = (0usize), setup = setup_rust_11c6ecd13036145d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_11c6ecd13036145d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_11c6ecd13036145d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_11c6ecd13036145d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_11c6ecd13036145d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_11c6ecd13036145d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_11c6ecd13036145d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_11c6ecd13036145d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_11c6ecd13036145d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_11c6ecd13036145d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_11c6ecd13036145d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_11c6ecd13036145d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_11c6ecd13036145d)]
    fn rust_11c6ecd13036145d(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_11c6ecd13036145d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11c6ecd13036145d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11C6ECD13036145D,
        GROUP_NAME,
        "count_rust_ym_dt_11c6ecd13036145d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11c6ecd13036145d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11c6ecd13036145d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11c6ecd13036145d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11c6ecd13036145d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11c6ecd13036145d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11c6ecd13036145d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11c6ecd13036145d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11c6ecd13036145d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11c6ecd13036145d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11c6ecd13036145d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11c6ecd13036145d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11c6ecd13036145d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11c6ecd13036145d)]
    fn reference_11c6ecd13036145d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11c6ecd13036145d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_de607e38b5c3df91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_DE607E38B5C3DF91, GROUP_NAME, "count_java_s_s_de607e38b5c3df91")]
    #[bench::empty(args = (0usize), setup = setup_native_de607e38b5c3df91)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_de607e38b5c3df91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_de607e38b5c3df91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_de607e38b5c3df91)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_de607e38b5c3df91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_de607e38b5c3df91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_de607e38b5c3df91)]
    #[bench::zero_run(args = (7usize), setup = setup_native_de607e38b5c3df91)]
    #[bench::space_run(args = (8usize), setup = setup_native_de607e38b5c3df91)]
    #[bench::newline_run(args = (9usize), setup = setup_native_de607e38b5c3df91)]
    #[bench::alternating(args = (10usize), setup = setup_native_de607e38b5c3df91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_de607e38b5c3df91)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_de607e38b5c3df91)]
    fn native_de607e38b5c3df91(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_de607e38b5c3df91"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de607e38b5c3df91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DE607E38B5C3DF91, GROUP_NAME, "count_rust_s_s_de607e38b5c3df91")]
    #[bench::empty(args = (0usize), setup = setup_rust_de607e38b5c3df91)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de607e38b5c3df91)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de607e38b5c3df91)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de607e38b5c3df91)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de607e38b5c3df91)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de607e38b5c3df91)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de607e38b5c3df91)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de607e38b5c3df91)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de607e38b5c3df91)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de607e38b5c3df91)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de607e38b5c3df91)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de607e38b5c3df91)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de607e38b5c3df91)]
    fn rust_de607e38b5c3df91(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de607e38b5c3df91"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de607e38b5c3df91(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE607E38B5C3DF91,
        GROUP_NAME,
        "count_rust_s_s_de607e38b5c3df91"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de607e38b5c3df91)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de607e38b5c3df91)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de607e38b5c3df91)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de607e38b5c3df91)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de607e38b5c3df91)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de607e38b5c3df91)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de607e38b5c3df91)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de607e38b5c3df91)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de607e38b5c3df91)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de607e38b5c3df91)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de607e38b5c3df91)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de607e38b5c3df91)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de607e38b5c3df91)]
    fn reference_de607e38b5c3df91(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de607e38b5c3df91"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d55048826e74e6d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D55048826E74E6D7,
        GROUP_NAME,
        "count_java_pattern_d55048826e74e6d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d55048826e74e6d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d55048826e74e6d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d55048826e74e6d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d55048826e74e6d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d55048826e74e6d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d55048826e74e6d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d55048826e74e6d7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d55048826e74e6d7)]
    #[bench::space_run(args = (8usize), setup = setup_native_d55048826e74e6d7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d55048826e74e6d7)]
    #[bench::alternating(args = (10usize), setup = setup_native_d55048826e74e6d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d55048826e74e6d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d55048826e74e6d7)]
    fn native_d55048826e74e6d7(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d55048826e74e6d7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d55048826e74e6d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D55048826E74E6D7,
        GROUP_NAME,
        "count_rust_pattern_d55048826e74e6d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d55048826e74e6d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d55048826e74e6d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d55048826e74e6d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d55048826e74e6d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d55048826e74e6d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d55048826e74e6d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d55048826e74e6d7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d55048826e74e6d7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d55048826e74e6d7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d55048826e74e6d7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d55048826e74e6d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d55048826e74e6d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d55048826e74e6d7)]
    fn rust_d55048826e74e6d7(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d55048826e74e6d7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d55048826e74e6d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D55048826E74E6D7,
        GROUP_NAME,
        "count_rust_pattern_d55048826e74e6d7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d55048826e74e6d7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d55048826e74e6d7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d55048826e74e6d7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d55048826e74e6d7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d55048826e74e6d7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d55048826e74e6d7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d55048826e74e6d7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d55048826e74e6d7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d55048826e74e6d7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d55048826e74e6d7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d55048826e74e6d7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d55048826e74e6d7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d55048826e74e6d7)]
    fn reference_d55048826e74e6d7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d55048826e74e6d7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a69210ac3f30ef1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A69210AC3F30EF1F,
        GROUP_NAME,
        "count_java_websocket_s_s_false_a69210ac3f30ef1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a69210ac3f30ef1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a69210ac3f30ef1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a69210ac3f30ef1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a69210ac3f30ef1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a69210ac3f30ef1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a69210ac3f30ef1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a69210ac3f30ef1f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a69210ac3f30ef1f)]
    #[bench::space_run(args = (8usize), setup = setup_native_a69210ac3f30ef1f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a69210ac3f30ef1f)]
    #[bench::alternating(args = (10usize), setup = setup_native_a69210ac3f30ef1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a69210ac3f30ef1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a69210ac3f30ef1f)]
    fn native_a69210ac3f30ef1f(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a69210ac3f30ef1f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a69210ac3f30ef1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A69210AC3F30EF1F,
        GROUP_NAME,
        "count_rust_websocket_s_s_false_a69210ac3f30ef1f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a69210ac3f30ef1f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a69210ac3f30ef1f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a69210ac3f30ef1f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a69210ac3f30ef1f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a69210ac3f30ef1f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a69210ac3f30ef1f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a69210ac3f30ef1f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a69210ac3f30ef1f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a69210ac3f30ef1f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a69210ac3f30ef1f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a69210ac3f30ef1f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a69210ac3f30ef1f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a69210ac3f30ef1f)]
    fn rust_a69210ac3f30ef1f(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a69210ac3f30ef1f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a69210ac3f30ef1f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A69210AC3F30EF1F,
        GROUP_NAME,
        "count_rust_websocket_s_s_false_a69210ac3f30ef1f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a69210ac3f30ef1f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a69210ac3f30ef1f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a69210ac3f30ef1f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a69210ac3f30ef1f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a69210ac3f30ef1f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a69210ac3f30ef1f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a69210ac3f30ef1f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a69210ac3f30ef1f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a69210ac3f30ef1f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a69210ac3f30ef1f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a69210ac3f30ef1f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a69210ac3f30ef1f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a69210ac3f30ef1f)]
    fn reference_a69210ac3f30ef1f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a69210ac3f30ef1f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8eb8c424c76a57d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_8EB8C424C76A57D1, GROUP_NAME, "count_java_s_8eb8c424c76a57d1")]
    #[bench::empty(args = (0usize), setup = setup_native_8eb8c424c76a57d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8eb8c424c76a57d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8eb8c424c76a57d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8eb8c424c76a57d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8eb8c424c76a57d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8eb8c424c76a57d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8eb8c424c76a57d1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8eb8c424c76a57d1)]
    #[bench::space_run(args = (8usize), setup = setup_native_8eb8c424c76a57d1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8eb8c424c76a57d1)]
    #[bench::alternating(args = (10usize), setup = setup_native_8eb8c424c76a57d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8eb8c424c76a57d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8eb8c424c76a57d1)]
    fn native_8eb8c424c76a57d1(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8eb8c424c76a57d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8eb8c424c76a57d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8EB8C424C76A57D1, GROUP_NAME, "count_rust_s_8eb8c424c76a57d1")]
    #[bench::empty(args = (0usize), setup = setup_rust_8eb8c424c76a57d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8eb8c424c76a57d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8eb8c424c76a57d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8eb8c424c76a57d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8eb8c424c76a57d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8eb8c424c76a57d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8eb8c424c76a57d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8eb8c424c76a57d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8eb8c424c76a57d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8eb8c424c76a57d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8eb8c424c76a57d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8eb8c424c76a57d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8eb8c424c76a57d1)]
    fn rust_8eb8c424c76a57d1(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8eb8c424c76a57d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8eb8c424c76a57d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8EB8C424C76A57D1,
        GROUP_NAME,
        "count_rust_s_8eb8c424c76a57d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8eb8c424c76a57d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8eb8c424c76a57d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8eb8c424c76a57d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8eb8c424c76a57d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8eb8c424c76a57d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8eb8c424c76a57d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8eb8c424c76a57d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8eb8c424c76a57d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8eb8c424c76a57d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8eb8c424c76a57d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8eb8c424c76a57d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8eb8c424c76a57d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8eb8c424c76a57d1)]
    fn reference_8eb8c424c76a57d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8eb8c424c76a57d1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5aa03c0d8c7770ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_5AA03C0D8C7770CE, GROUP_NAME, "count_java_0_9_5aa03c0d8c7770ce")]
    #[bench::empty(args = (0usize), setup = setup_native_5aa03c0d8c7770ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5aa03c0d8c7770ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5aa03c0d8c7770ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5aa03c0d8c7770ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5aa03c0d8c7770ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5aa03c0d8c7770ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5aa03c0d8c7770ce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5aa03c0d8c7770ce)]
    #[bench::space_run(args = (8usize), setup = setup_native_5aa03c0d8c7770ce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5aa03c0d8c7770ce)]
    #[bench::alternating(args = (10usize), setup = setup_native_5aa03c0d8c7770ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5aa03c0d8c7770ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5aa03c0d8c7770ce)]
    fn native_5aa03c0d8c7770ce(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5aa03c0d8c7770ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5aa03c0d8c7770ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5AA03C0D8C7770CE, GROUP_NAME, "count_rust_0_9_5aa03c0d8c7770ce")]
    #[bench::empty(args = (0usize), setup = setup_rust_5aa03c0d8c7770ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5aa03c0d8c7770ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5aa03c0d8c7770ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5aa03c0d8c7770ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5aa03c0d8c7770ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5aa03c0d8c7770ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5aa03c0d8c7770ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5aa03c0d8c7770ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5aa03c0d8c7770ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5aa03c0d8c7770ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5aa03c0d8c7770ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5aa03c0d8c7770ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5aa03c0d8c7770ce)]
    fn rust_5aa03c0d8c7770ce(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5aa03c0d8c7770ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5aa03c0d8c7770ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5AA03C0D8C7770CE,
        GROUP_NAME,
        "count_rust_0_9_5aa03c0d8c7770ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5aa03c0d8c7770ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5aa03c0d8c7770ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5aa03c0d8c7770ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5aa03c0d8c7770ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5aa03c0d8c7770ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5aa03c0d8c7770ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5aa03c0d8c7770ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5aa03c0d8c7770ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5aa03c0d8c7770ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5aa03c0d8c7770ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5aa03c0d8c7770ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5aa03c0d8c7770ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5aa03c0d8c7770ce)]
    fn reference_5aa03c0d8c7770ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5aa03c0d8c7770ce"
        );
        std::hint::black_box(result)
    }
    fn setup_native_211b976a49999444(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_211B976A49999444,
        GROUP_NAME,
        "count_java_realms_211b976a49999444"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_211b976a49999444)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_211b976a49999444)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_211b976a49999444)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_211b976a49999444)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_211b976a49999444)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_211b976a49999444)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_211b976a49999444)]
    #[bench::zero_run(args = (7usize), setup = setup_native_211b976a49999444)]
    #[bench::space_run(args = (8usize), setup = setup_native_211b976a49999444)]
    #[bench::newline_run(args = (9usize), setup = setup_native_211b976a49999444)]
    #[bench::alternating(args = (10usize), setup = setup_native_211b976a49999444)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_211b976a49999444)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_211b976a49999444)]
    fn native_211b976a49999444(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_211b976a49999444"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_211b976a49999444(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_211B976A49999444,
        GROUP_NAME,
        "count_rust_realms_211b976a49999444"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_211b976a49999444)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_211b976a49999444)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_211b976a49999444)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_211b976a49999444)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_211b976a49999444)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_211b976a49999444)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_211b976a49999444)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_211b976a49999444)]
    #[bench::space_run(args = (8usize), setup = setup_rust_211b976a49999444)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_211b976a49999444)]
    #[bench::alternating(args = (10usize), setup = setup_rust_211b976a49999444)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_211b976a49999444)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_211b976a49999444)]
    fn rust_211b976a49999444(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_211b976a49999444"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_211b976a49999444(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_211B976A49999444,
        GROUP_NAME,
        "count_rust_realms_211b976a49999444"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_211b976a49999444)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_211b976a49999444)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_211b976a49999444)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_211b976a49999444)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_211b976a49999444)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_211b976a49999444)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_211b976a49999444)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_211b976a49999444)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_211b976a49999444)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_211b976a49999444)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_211b976a49999444)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_211b976a49999444)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_211b976a49999444)]
    fn reference_211b976a49999444(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_211b976a49999444"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cbde9751ad0eb0a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CBDE9751AD0EB0A9,
        GROUP_NAME,
        "count_java_error_code_0_9a_cbde9751ad0eb0a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cbde9751ad0eb0a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cbde9751ad0eb0a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cbde9751ad0eb0a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cbde9751ad0eb0a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cbde9751ad0eb0a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cbde9751ad0eb0a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cbde9751ad0eb0a9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cbde9751ad0eb0a9)]
    #[bench::space_run(args = (8usize), setup = setup_native_cbde9751ad0eb0a9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cbde9751ad0eb0a9)]
    #[bench::alternating(args = (10usize), setup = setup_native_cbde9751ad0eb0a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cbde9751ad0eb0a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cbde9751ad0eb0a9)]
    fn native_cbde9751ad0eb0a9(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cbde9751ad0eb0a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cbde9751ad0eb0a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CBDE9751AD0EB0A9,
        GROUP_NAME,
        "count_rust_error_code_0_9a_cbde9751ad0eb0a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cbde9751ad0eb0a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cbde9751ad0eb0a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cbde9751ad0eb0a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cbde9751ad0eb0a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cbde9751ad0eb0a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cbde9751ad0eb0a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cbde9751ad0eb0a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cbde9751ad0eb0a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cbde9751ad0eb0a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cbde9751ad0eb0a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cbde9751ad0eb0a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cbde9751ad0eb0a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cbde9751ad0eb0a9)]
    fn rust_cbde9751ad0eb0a9(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cbde9751ad0eb0a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cbde9751ad0eb0a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CBDE9751AD0EB0A9,
        GROUP_NAME,
        "count_rust_error_code_0_9a_cbde9751ad0eb0a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cbde9751ad0eb0a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cbde9751ad0eb0a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cbde9751ad0eb0a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cbde9751ad0eb0a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cbde9751ad0eb0a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cbde9751ad0eb0a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cbde9751ad0eb0a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cbde9751ad0eb0a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cbde9751ad0eb0a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cbde9751ad0eb0a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cbde9751ad0eb0a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cbde9751ad0eb0a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cbde9751ad0eb0a9)]
    fn reference_cbde9751ad0eb0a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cbde9751ad0eb0a9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e2eecaa1b8051893(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E2EECAA1B8051893,
        GROUP_NAME,
        "count_java_acceptsecuritycontext_error_e2eecaa1b8051893"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e2eecaa1b8051893)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e2eecaa1b8051893)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e2eecaa1b8051893)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e2eecaa1b8051893)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e2eecaa1b8051893)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e2eecaa1b8051893)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e2eecaa1b8051893)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e2eecaa1b8051893)]
    #[bench::space_run(args = (8usize), setup = setup_native_e2eecaa1b8051893)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e2eecaa1b8051893)]
    #[bench::alternating(args = (10usize), setup = setup_native_e2eecaa1b8051893)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e2eecaa1b8051893)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e2eecaa1b8051893)]
    fn native_e2eecaa1b8051893(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e2eecaa1b8051893"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2eecaa1b8051893(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E2EECAA1B8051893,
        GROUP_NAME,
        "count_rust_acceptsecuritycontext_error_e2eecaa1b8051893"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e2eecaa1b8051893)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2eecaa1b8051893)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2eecaa1b8051893)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2eecaa1b8051893)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2eecaa1b8051893)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2eecaa1b8051893)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2eecaa1b8051893)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2eecaa1b8051893)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2eecaa1b8051893)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2eecaa1b8051893)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2eecaa1b8051893)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2eecaa1b8051893)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2eecaa1b8051893)]
    fn rust_e2eecaa1b8051893(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2eecaa1b8051893"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2eecaa1b8051893(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2EECAA1B8051893,
        GROUP_NAME,
        "count_rust_acceptsecuritycontext_error_e2eecaa1b8051893"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2eecaa1b8051893)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2eecaa1b8051893)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2eecaa1b8051893)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2eecaa1b8051893)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2eecaa1b8051893)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2eecaa1b8051893)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2eecaa1b8051893)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2eecaa1b8051893)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2eecaa1b8051893)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2eecaa1b8051893)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2eecaa1b8051893)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2eecaa1b8051893)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2eecaa1b8051893)]
    fn reference_e2eecaa1b8051893(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2eecaa1b8051893"
        );
        std::hint::black_box(result)
    }
    fn setup_native_08ea743c3cda362c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_08EA743C3CDA362C,
        GROUP_NAME,
        "count_java_you_have_local_changes_08ea743c3cda362c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_08ea743c3cda362c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_08ea743c3cda362c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_08ea743c3cda362c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_08ea743c3cda362c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_08ea743c3cda362c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_08ea743c3cda362c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_08ea743c3cda362c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_08ea743c3cda362c)]
    #[bench::space_run(args = (8usize), setup = setup_native_08ea743c3cda362c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_08ea743c3cda362c)]
    #[bench::alternating(args = (10usize), setup = setup_native_08ea743c3cda362c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_08ea743c3cda362c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_08ea743c3cda362c)]
    fn native_08ea743c3cda362c(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_08ea743c3cda362c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08ea743c3cda362c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08EA743C3CDA362C,
        GROUP_NAME,
        "count_rust_you_have_local_changes_08ea743c3cda362c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08ea743c3cda362c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08ea743c3cda362c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08ea743c3cda362c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08ea743c3cda362c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08ea743c3cda362c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08ea743c3cda362c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08ea743c3cda362c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08ea743c3cda362c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08ea743c3cda362c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08ea743c3cda362c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08ea743c3cda362c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08ea743c3cda362c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08ea743c3cda362c)]
    fn rust_08ea743c3cda362c(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08ea743c3cda362c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08ea743c3cda362c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08EA743C3CDA362C,
        GROUP_NAME,
        "count_rust_you_have_local_changes_08ea743c3cda362c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08ea743c3cda362c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08ea743c3cda362c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08ea743c3cda362c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08ea743c3cda362c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08ea743c3cda362c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08ea743c3cda362c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08ea743c3cda362c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08ea743c3cda362c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08ea743c3cda362c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08ea743c3cda362c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08ea743c3cda362c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08ea743c3cda362c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08ea743c3cda362c)]
    fn reference_08ea743c3cda362c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08ea743c3cda362c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_29d8f0a2452f4ac8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_29D8F0A2452F4AC8,
        GROUP_NAME,
        "count_java_your_local_changes_to_29d8f0a2452f4ac8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_29d8f0a2452f4ac8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_29d8f0a2452f4ac8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_29d8f0a2452f4ac8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_29d8f0a2452f4ac8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_29d8f0a2452f4ac8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_29d8f0a2452f4ac8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_29d8f0a2452f4ac8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_29d8f0a2452f4ac8)]
    #[bench::space_run(args = (8usize), setup = setup_native_29d8f0a2452f4ac8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_29d8f0a2452f4ac8)]
    #[bench::alternating(args = (10usize), setup = setup_native_29d8f0a2452f4ac8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_29d8f0a2452f4ac8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_29d8f0a2452f4ac8)]
    fn native_29d8f0a2452f4ac8(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_29d8f0a2452f4ac8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29d8f0a2452f4ac8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_29D8F0A2452F4AC8,
        GROUP_NAME,
        "count_rust_your_local_changes_to_29d8f0a2452f4ac8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_29d8f0a2452f4ac8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29d8f0a2452f4ac8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29d8f0a2452f4ac8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29d8f0a2452f4ac8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29d8f0a2452f4ac8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29d8f0a2452f4ac8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29d8f0a2452f4ac8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29d8f0a2452f4ac8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29d8f0a2452f4ac8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29d8f0a2452f4ac8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29d8f0a2452f4ac8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29d8f0a2452f4ac8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29d8f0a2452f4ac8)]
    fn rust_29d8f0a2452f4ac8(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29d8f0a2452f4ac8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29d8f0a2452f4ac8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29D8F0A2452F4AC8,
        GROUP_NAME,
        "count_rust_your_local_changes_to_29d8f0a2452f4ac8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29d8f0a2452f4ac8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29d8f0a2452f4ac8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29d8f0a2452f4ac8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29d8f0a2452f4ac8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29d8f0a2452f4ac8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29d8f0a2452f4ac8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29d8f0a2452f4ac8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29d8f0a2452f4ac8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29d8f0a2452f4ac8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29d8f0a2452f4ac8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29d8f0a2452f4ac8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29d8f0a2452f4ac8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29d8f0a2452f4ac8)]
    fn reference_29d8f0a2452f4ac8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29d8f0a2452f4ac8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5a95756d296fd706(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5A95756D296FD706,
        GROUP_NAME,
        "count_java_entry_would_be_overwritten_5a95756d296fd706"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5a95756d296fd706)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5a95756d296fd706)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5a95756d296fd706)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5a95756d296fd706)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5a95756d296fd706)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5a95756d296fd706)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5a95756d296fd706)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5a95756d296fd706)]
    #[bench::space_run(args = (8usize), setup = setup_native_5a95756d296fd706)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5a95756d296fd706)]
    #[bench::alternating(args = (10usize), setup = setup_native_5a95756d296fd706)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5a95756d296fd706)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5a95756d296fd706)]
    fn native_5a95756d296fd706(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5a95756d296fd706"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5a95756d296fd706(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5A95756D296FD706,
        GROUP_NAME,
        "count_rust_entry_would_be_overwritten_5a95756d296fd706"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5a95756d296fd706)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5a95756d296fd706)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5a95756d296fd706)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5a95756d296fd706)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5a95756d296fd706)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5a95756d296fd706)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5a95756d296fd706)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5a95756d296fd706)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5a95756d296fd706)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5a95756d296fd706)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5a95756d296fd706)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5a95756d296fd706)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5a95756d296fd706)]
    fn rust_5a95756d296fd706(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5a95756d296fd706"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a95756d296fd706(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A95756D296FD706,
        GROUP_NAME,
        "count_rust_entry_would_be_overwritten_5a95756d296fd706"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a95756d296fd706)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a95756d296fd706)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a95756d296fd706)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a95756d296fd706)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a95756d296fd706)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a95756d296fd706)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a95756d296fd706)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a95756d296fd706)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a95756d296fd706)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a95756d296fd706)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a95756d296fd706)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a95756d296fd706)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a95756d296fd706)]
    fn reference_5a95756d296fd706(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a95756d296fd706"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f04b1f23733838d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F04B1F23733838D,
        GROUP_NAME,
        "count_rust_s_stats_start_nstats_5f04b1f23733838d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f04b1f23733838d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f04b1f23733838d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f04b1f23733838d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f04b1f23733838d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f04b1f23733838d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f04b1f23733838d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f04b1f23733838d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f04b1f23733838d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f04b1f23733838d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f04b1f23733838d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f04b1f23733838d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f04b1f23733838d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f04b1f23733838d)]
    fn rust_5f04b1f23733838d(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f04b1f23733838d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f04b1f23733838d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F04B1F23733838D,
        GROUP_NAME,
        "count_rust_s_stats_start_nstats_5f04b1f23733838d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f04b1f23733838d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f04b1f23733838d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f04b1f23733838d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f04b1f23733838d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f04b1f23733838d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f04b1f23733838d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f04b1f23733838d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f04b1f23733838d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f04b1f23733838d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f04b1f23733838d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f04b1f23733838d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f04b1f23733838d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f04b1f23733838d)]
    fn reference_5f04b1f23733838d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f04b1f23733838d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_73f67e70cbe4ded0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_73F67E70CBE4DED0,
        GROUP_NAME,
        "count_java_untracked_working_tree_file_73f67e70cbe4ded0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_73f67e70cbe4ded0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_73f67e70cbe4ded0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_73f67e70cbe4ded0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_73f67e70cbe4ded0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_73f67e70cbe4ded0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_73f67e70cbe4ded0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_73f67e70cbe4ded0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_73f67e70cbe4ded0)]
    #[bench::space_run(args = (8usize), setup = setup_native_73f67e70cbe4ded0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_73f67e70cbe4ded0)]
    #[bench::alternating(args = (10usize), setup = setup_native_73f67e70cbe4ded0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_73f67e70cbe4ded0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_73f67e70cbe4ded0)]
    fn native_73f67e70cbe4ded0(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_73f67e70cbe4ded0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_73f67e70cbe4ded0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_73F67E70CBE4DED0,
        GROUP_NAME,
        "count_rust_untracked_working_tree_file_73f67e70cbe4ded0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_73f67e70cbe4ded0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_73f67e70cbe4ded0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_73f67e70cbe4ded0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_73f67e70cbe4ded0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_73f67e70cbe4ded0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_73f67e70cbe4ded0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_73f67e70cbe4ded0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_73f67e70cbe4ded0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_73f67e70cbe4ded0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_73f67e70cbe4ded0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_73f67e70cbe4ded0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_73f67e70cbe4ded0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_73f67e70cbe4ded0)]
    fn rust_73f67e70cbe4ded0(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_73f67e70cbe4ded0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_73f67e70cbe4ded0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_73F67E70CBE4DED0,
        GROUP_NAME,
        "count_rust_untracked_working_tree_file_73f67e70cbe4ded0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_73f67e70cbe4ded0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_73f67e70cbe4ded0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_73f67e70cbe4ded0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_73f67e70cbe4ded0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_73f67e70cbe4ded0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_73f67e70cbe4ded0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_73f67e70cbe4ded0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_73f67e70cbe4ded0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_73f67e70cbe4ded0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_73f67e70cbe4ded0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_73f67e70cbe4ded0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_73f67e70cbe4ded0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_73f67e70cbe4ded0)]
    fn reference_73f67e70cbe4ded0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_73f67e70cbe4ded0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e9e1a5d90ff503d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E9E1A5D90FF503D8,
        GROUP_NAME,
        "count_java_entry_not_uptodate_cannot_e9e1a5d90ff503d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e9e1a5d90ff503d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e9e1a5d90ff503d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e9e1a5d90ff503d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e9e1a5d90ff503d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e9e1a5d90ff503d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e9e1a5d90ff503d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e9e1a5d90ff503d8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e9e1a5d90ff503d8)]
    #[bench::space_run(args = (8usize), setup = setup_native_e9e1a5d90ff503d8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e9e1a5d90ff503d8)]
    #[bench::alternating(args = (10usize), setup = setup_native_e9e1a5d90ff503d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e9e1a5d90ff503d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e9e1a5d90ff503d8)]
    fn native_e9e1a5d90ff503d8(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e9e1a5d90ff503d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9e1a5d90ff503d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9E1A5D90FF503D8,
        GROUP_NAME,
        "count_rust_entry_not_uptodate_cannot_e9e1a5d90ff503d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9e1a5d90ff503d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9e1a5d90ff503d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9e1a5d90ff503d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9e1a5d90ff503d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9e1a5d90ff503d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9e1a5d90ff503d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9e1a5d90ff503d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9e1a5d90ff503d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9e1a5d90ff503d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9e1a5d90ff503d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9e1a5d90ff503d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9e1a5d90ff503d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9e1a5d90ff503d8)]
    fn rust_e9e1a5d90ff503d8(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9e1a5d90ff503d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9e1a5d90ff503d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9E1A5D90FF503D8,
        GROUP_NAME,
        "count_rust_entry_not_uptodate_cannot_e9e1a5d90ff503d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9e1a5d90ff503d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9e1a5d90ff503d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9e1a5d90ff503d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9e1a5d90ff503d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9e1a5d90ff503d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9e1a5d90ff503d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9e1a5d90ff503d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9e1a5d90ff503d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9e1a5d90ff503d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9e1a5d90ff503d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9e1a5d90ff503d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9e1a5d90ff503d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9e1a5d90ff503d8)]
    fn reference_e9e1a5d90ff503d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9e1a5d90ff503d8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_20be64b3c5548ca0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_20BE64B3C5548CA0, GROUP_NAME, "count_java_xml_20be64b3c5548ca0")]
    #[bench::empty(args = (0usize), setup = setup_native_20be64b3c5548ca0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_20be64b3c5548ca0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_20be64b3c5548ca0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_20be64b3c5548ca0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_20be64b3c5548ca0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_20be64b3c5548ca0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_20be64b3c5548ca0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_20be64b3c5548ca0)]
    #[bench::space_run(args = (8usize), setup = setup_native_20be64b3c5548ca0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_20be64b3c5548ca0)]
    #[bench::alternating(args = (10usize), setup = setup_native_20be64b3c5548ca0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_20be64b3c5548ca0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_20be64b3c5548ca0)]
    fn native_20be64b3c5548ca0(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_20be64b3c5548ca0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20be64b3c5548ca0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_20BE64B3C5548CA0, GROUP_NAME, "count_rust_xml_20be64b3c5548ca0")]
    #[bench::empty(args = (0usize), setup = setup_rust_20be64b3c5548ca0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20be64b3c5548ca0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20be64b3c5548ca0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20be64b3c5548ca0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20be64b3c5548ca0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20be64b3c5548ca0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20be64b3c5548ca0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20be64b3c5548ca0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20be64b3c5548ca0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20be64b3c5548ca0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20be64b3c5548ca0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20be64b3c5548ca0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20be64b3c5548ca0)]
    fn rust_20be64b3c5548ca0(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20be64b3c5548ca0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20be64b3c5548ca0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20BE64B3C5548CA0,
        GROUP_NAME,
        "count_rust_xml_20be64b3c5548ca0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20be64b3c5548ca0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20be64b3c5548ca0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20be64b3c5548ca0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20be64b3c5548ca0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20be64b3c5548ca0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20be64b3c5548ca0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20be64b3c5548ca0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20be64b3c5548ca0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20be64b3c5548ca0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20be64b3c5548ca0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20be64b3c5548ca0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20be64b3c5548ca0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20be64b3c5548ca0)]
    fn reference_20be64b3c5548ca0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20be64b3c5548ca0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_85e42329190d350c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_85E42329190D350C,
        GROUP_NAME,
        "count_rust_parquet_85e42329190d350c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_85e42329190d350c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_85e42329190d350c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_85e42329190d350c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_85e42329190d350c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_85e42329190d350c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_85e42329190d350c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_85e42329190d350c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_85e42329190d350c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_85e42329190d350c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_85e42329190d350c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_85e42329190d350c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_85e42329190d350c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_85e42329190d350c)]
    fn rust_85e42329190d350c(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_85e42329190d350c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85e42329190d350c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85E42329190D350C,
        GROUP_NAME,
        "count_rust_parquet_85e42329190d350c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85e42329190d350c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85e42329190d350c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85e42329190d350c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85e42329190d350c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85e42329190d350c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85e42329190d350c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85e42329190d350c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85e42329190d350c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85e42329190d350c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85e42329190d350c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85e42329190d350c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85e42329190d350c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85e42329190d350c)]
    fn reference_85e42329190d350c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85e42329190d350c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d77a3521340377ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D77A3521340377EE, GROUP_NAME, "count_rust_json_d77a3521340377ee")]
    #[bench::empty(args = (0usize), setup = setup_rust_d77a3521340377ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d77a3521340377ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d77a3521340377ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d77a3521340377ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d77a3521340377ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d77a3521340377ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d77a3521340377ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d77a3521340377ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d77a3521340377ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d77a3521340377ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d77a3521340377ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d77a3521340377ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d77a3521340377ee)]
    fn rust_d77a3521340377ee(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d77a3521340377ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d77a3521340377ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D77A3521340377EE,
        GROUP_NAME,
        "count_rust_json_d77a3521340377ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d77a3521340377ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d77a3521340377ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d77a3521340377ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d77a3521340377ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d77a3521340377ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d77a3521340377ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d77a3521340377ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d77a3521340377ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d77a3521340377ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d77a3521340377ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d77a3521340377ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d77a3521340377ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d77a3521340377ee)]
    fn reference_d77a3521340377ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d77a3521340377ee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_db68262b4be690f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_DB68262B4BE690F6, GROUP_NAME, "count_java_s_db68262b4be690f6")]
    #[bench::empty(args = (0usize), setup = setup_native_db68262b4be690f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_db68262b4be690f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_db68262b4be690f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_db68262b4be690f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_db68262b4be690f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_db68262b4be690f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_db68262b4be690f6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_db68262b4be690f6)]
    #[bench::space_run(args = (8usize), setup = setup_native_db68262b4be690f6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_db68262b4be690f6)]
    #[bench::alternating(args = (10usize), setup = setup_native_db68262b4be690f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_db68262b4be690f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_db68262b4be690f6)]
    fn native_db68262b4be690f6(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_db68262b4be690f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db68262b4be690f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DB68262B4BE690F6, GROUP_NAME, "count_rust_s_db68262b4be690f6")]
    #[bench::empty(args = (0usize), setup = setup_rust_db68262b4be690f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db68262b4be690f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db68262b4be690f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db68262b4be690f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db68262b4be690f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db68262b4be690f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db68262b4be690f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db68262b4be690f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db68262b4be690f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db68262b4be690f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db68262b4be690f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db68262b4be690f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db68262b4be690f6)]
    fn rust_db68262b4be690f6(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db68262b4be690f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db68262b4be690f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB68262B4BE690F6,
        GROUP_NAME,
        "count_rust_s_db68262b4be690f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db68262b4be690f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db68262b4be690f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db68262b4be690f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db68262b4be690f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db68262b4be690f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db68262b4be690f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db68262b4be690f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db68262b4be690f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db68262b4be690f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db68262b4be690f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db68262b4be690f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db68262b4be690f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db68262b4be690f6)]
    fn reference_db68262b4be690f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db68262b4be690f6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e4a6084b780ce2f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E4A6084B780CE2F3,
        GROUP_NAME,
        "count_java_s_at_e4a6084b780ce2f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e4a6084b780ce2f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e4a6084b780ce2f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e4a6084b780ce2f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e4a6084b780ce2f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e4a6084b780ce2f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e4a6084b780ce2f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e4a6084b780ce2f3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e4a6084b780ce2f3)]
    #[bench::space_run(args = (8usize), setup = setup_native_e4a6084b780ce2f3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e4a6084b780ce2f3)]
    #[bench::alternating(args = (10usize), setup = setup_native_e4a6084b780ce2f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e4a6084b780ce2f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e4a6084b780ce2f3)]
    fn native_e4a6084b780ce2f3(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e4a6084b780ce2f3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e4a6084b780ce2f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E4A6084B780CE2F3, GROUP_NAME, "count_rust_s_at_e4a6084b780ce2f3")]
    #[bench::empty(args = (0usize), setup = setup_rust_e4a6084b780ce2f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e4a6084b780ce2f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e4a6084b780ce2f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e4a6084b780ce2f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e4a6084b780ce2f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e4a6084b780ce2f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e4a6084b780ce2f3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e4a6084b780ce2f3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e4a6084b780ce2f3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e4a6084b780ce2f3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e4a6084b780ce2f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e4a6084b780ce2f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e4a6084b780ce2f3)]
    fn rust_e4a6084b780ce2f3(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e4a6084b780ce2f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e4a6084b780ce2f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E4A6084B780CE2F3,
        GROUP_NAME,
        "count_rust_s_at_e4a6084b780ce2f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e4a6084b780ce2f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e4a6084b780ce2f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e4a6084b780ce2f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e4a6084b780ce2f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e4a6084b780ce2f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e4a6084b780ce2f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e4a6084b780ce2f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e4a6084b780ce2f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e4a6084b780ce2f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e4a6084b780ce2f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e4a6084b780ce2f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e4a6084b780ce2f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e4a6084b780ce2f3)]
    fn reference_e4a6084b780ce2f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e4a6084b780ce2f3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6efcca2716278062(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6EFCCA2716278062,
        GROUP_NAME,
        "count_java_pattern_6efcca2716278062"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6efcca2716278062)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6efcca2716278062)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6efcca2716278062)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6efcca2716278062)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6efcca2716278062)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6efcca2716278062)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6efcca2716278062)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6efcca2716278062)]
    #[bench::space_run(args = (8usize), setup = setup_native_6efcca2716278062)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6efcca2716278062)]
    #[bench::alternating(args = (10usize), setup = setup_native_6efcca2716278062)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6efcca2716278062)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6efcca2716278062)]
    fn native_6efcca2716278062(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6efcca2716278062"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6efcca2716278062(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6EFCCA2716278062,
        GROUP_NAME,
        "count_rust_pattern_6efcca2716278062"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6efcca2716278062)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6efcca2716278062)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6efcca2716278062)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6efcca2716278062)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6efcca2716278062)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6efcca2716278062)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6efcca2716278062)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6efcca2716278062)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6efcca2716278062)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6efcca2716278062)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6efcca2716278062)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6efcca2716278062)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6efcca2716278062)]
    fn rust_6efcca2716278062(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6efcca2716278062"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6efcca2716278062(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6EFCCA2716278062,
        GROUP_NAME,
        "count_rust_pattern_6efcca2716278062"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6efcca2716278062)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6efcca2716278062)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6efcca2716278062)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6efcca2716278062)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6efcca2716278062)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6efcca2716278062)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6efcca2716278062)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6efcca2716278062)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6efcca2716278062)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6efcca2716278062)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6efcca2716278062)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6efcca2716278062)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6efcca2716278062)]
    fn reference_6efcca2716278062(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6efcca2716278062"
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
                criterion::BenchmarkId::new(NATIVE_E1D2EE1A37E0D939.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e1d2ee1a37e0d939(regime);
                    bencher.iter(|| native_e1d2ee1a37e0d939(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1D2EE1A37E0D939.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1d2ee1a37e0d939(regime);
                    bencher.iter(|| rust_e1d2ee1a37e0d939(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1D2EE1A37E0D939.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1d2ee1a37e0d939(regime);
                    bencher.iter(|| reference_e1d2ee1a37e0d939(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0A17F7FD739AB18D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0a17f7fd739ab18d(regime);
                    bencher.iter(|| native_0a17f7fd739ab18d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A17F7FD739AB18D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a17f7fd739ab18d(regime);
                    bencher.iter(|| rust_0a17f7fd739ab18d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A17F7FD739AB18D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a17f7fd739ab18d(regime);
                    bencher.iter(|| reference_0a17f7fd739ab18d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_18E23D3A5C3D8078.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_18e23d3a5c3d8078(regime);
                    bencher.iter(|| native_18e23d3a5c3d8078(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18E23D3A5C3D8078.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18e23d3a5c3d8078(regime);
                    bencher.iter(|| rust_18e23d3a5c3d8078(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18E23D3A5C3D8078.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18e23d3a5c3d8078(regime);
                    bencher.iter(|| reference_18e23d3a5c3d8078(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_99B88EF0613D41AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_99b88ef0613d41aa(regime);
                    bencher.iter(|| native_99b88ef0613d41aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99B88EF0613D41AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99b88ef0613d41aa(regime);
                    bencher.iter(|| rust_99b88ef0613d41aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99B88EF0613D41AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99b88ef0613d41aa(regime);
                    bencher.iter(|| reference_99b88ef0613d41aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DC33D1657035C69D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dc33d1657035c69d(regime);
                    bencher.iter(|| native_dc33d1657035c69d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DC33D1657035C69D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dc33d1657035c69d(regime);
                    bencher.iter(|| rust_dc33d1657035c69d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC33D1657035C69D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc33d1657035c69d(regime);
                    bencher.iter(|| reference_dc33d1657035c69d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A73A968BB18309D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a73a968bb18309d0(regime);
                    bencher.iter(|| native_a73a968bb18309d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A73A968BB18309D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a73a968bb18309d0(regime);
                    bencher.iter(|| rust_a73a968bb18309d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A73A968BB18309D0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a73a968bb18309d0(regime);
                    bencher.iter(|| reference_a73a968bb18309d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C10BBB76E504FD24.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c10bbb76e504fd24(regime);
                    bencher.iter(|| native_c10bbb76e504fd24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C10BBB76E504FD24.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c10bbb76e504fd24(regime);
                    bencher.iter(|| rust_c10bbb76e504fd24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C10BBB76E504FD24.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c10bbb76e504fd24(regime);
                    bencher.iter(|| reference_c10bbb76e504fd24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_209FF2BF788356E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_209ff2bf788356e1(regime);
                    bencher.iter(|| native_209ff2bf788356e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_209FF2BF788356E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_209ff2bf788356e1(regime);
                    bencher.iter(|| rust_209ff2bf788356e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_209FF2BF788356E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_209ff2bf788356e1(regime);
                    bencher.iter(|| reference_209ff2bf788356e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8779F97B28506311.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8779f97b28506311(regime);
                    bencher.iter(|| native_8779f97b28506311(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8779F97B28506311.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8779f97b28506311(regime);
                    bencher.iter(|| rust_8779f97b28506311(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8779F97B28506311.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8779f97b28506311(regime);
                    bencher.iter(|| reference_8779f97b28506311(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F7C11D8738CC6C8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f7c11d8738cc6c8b(regime);
                    bencher.iter(|| native_f7c11d8738cc6c8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7C11D8738CC6C8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7c11d8738cc6c8b(regime);
                    bencher.iter(|| rust_f7c11d8738cc6c8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7C11D8738CC6C8B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7c11d8738cc6c8b(regime);
                    bencher.iter(|| reference_f7c11d8738cc6c8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5F3CFE9B9F7B5D79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5f3cfe9b9f7b5d79(regime);
                    bencher.iter(|| native_5f3cfe9b9f7b5d79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F3CFE9B9F7B5D79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f3cfe9b9f7b5d79(regime);
                    bencher.iter(|| rust_5f3cfe9b9f7b5d79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F3CFE9B9F7B5D79.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f3cfe9b9f7b5d79(regime);
                    bencher.iter(|| reference_5f3cfe9b9f7b5d79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_11C6ECD13036145D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_11c6ecd13036145d(regime);
                    bencher.iter(|| native_11c6ecd13036145d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_11C6ECD13036145D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_11c6ecd13036145d(regime);
                    bencher.iter(|| rust_11c6ecd13036145d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11C6ECD13036145D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11c6ecd13036145d(regime);
                    bencher.iter(|| reference_11c6ecd13036145d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DE607E38B5C3DF91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_de607e38b5c3df91(regime);
                    bencher.iter(|| native_de607e38b5c3df91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE607E38B5C3DF91.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de607e38b5c3df91(regime);
                    bencher.iter(|| rust_de607e38b5c3df91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE607E38B5C3DF91.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de607e38b5c3df91(regime);
                    bencher.iter(|| reference_de607e38b5c3df91(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D55048826E74E6D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d55048826e74e6d7(regime);
                    bencher.iter(|| native_d55048826e74e6d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D55048826E74E6D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d55048826e74e6d7(regime);
                    bencher.iter(|| rust_d55048826e74e6d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D55048826E74E6D7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d55048826e74e6d7(regime);
                    bencher.iter(|| reference_d55048826e74e6d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A69210AC3F30EF1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a69210ac3f30ef1f(regime);
                    bencher.iter(|| native_a69210ac3f30ef1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A69210AC3F30EF1F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a69210ac3f30ef1f(regime);
                    bencher.iter(|| rust_a69210ac3f30ef1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A69210AC3F30EF1F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a69210ac3f30ef1f(regime);
                    bencher.iter(|| reference_a69210ac3f30ef1f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8EB8C424C76A57D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8eb8c424c76a57d1(regime);
                    bencher.iter(|| native_8eb8c424c76a57d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8EB8C424C76A57D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8eb8c424c76a57d1(regime);
                    bencher.iter(|| rust_8eb8c424c76a57d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8EB8C424C76A57D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8eb8c424c76a57d1(regime);
                    bencher.iter(|| reference_8eb8c424c76a57d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5AA03C0D8C7770CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5aa03c0d8c7770ce(regime);
                    bencher.iter(|| native_5aa03c0d8c7770ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5AA03C0D8C7770CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5aa03c0d8c7770ce(regime);
                    bencher.iter(|| rust_5aa03c0d8c7770ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5AA03C0D8C7770CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5aa03c0d8c7770ce(regime);
                    bencher.iter(|| reference_5aa03c0d8c7770ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_211B976A49999444.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_211b976a49999444(regime);
                    bencher.iter(|| native_211b976a49999444(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_211B976A49999444.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_211b976a49999444(regime);
                    bencher.iter(|| rust_211b976a49999444(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_211B976A49999444.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_211b976a49999444(regime);
                    bencher.iter(|| reference_211b976a49999444(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CBDE9751AD0EB0A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cbde9751ad0eb0a9(regime);
                    bencher.iter(|| native_cbde9751ad0eb0a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CBDE9751AD0EB0A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cbde9751ad0eb0a9(regime);
                    bencher.iter(|| rust_cbde9751ad0eb0a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CBDE9751AD0EB0A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cbde9751ad0eb0a9(regime);
                    bencher.iter(|| reference_cbde9751ad0eb0a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E2EECAA1B8051893.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e2eecaa1b8051893(regime);
                    bencher.iter(|| native_e2eecaa1b8051893(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2EECAA1B8051893.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2eecaa1b8051893(regime);
                    bencher.iter(|| rust_e2eecaa1b8051893(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2EECAA1B8051893.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2eecaa1b8051893(regime);
                    bencher.iter(|| reference_e2eecaa1b8051893(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_08EA743C3CDA362C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_08ea743c3cda362c(regime);
                    bencher.iter(|| native_08ea743c3cda362c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08EA743C3CDA362C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08ea743c3cda362c(regime);
                    bencher.iter(|| rust_08ea743c3cda362c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08EA743C3CDA362C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08ea743c3cda362c(regime);
                    bencher.iter(|| reference_08ea743c3cda362c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_29D8F0A2452F4AC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_29d8f0a2452f4ac8(regime);
                    bencher.iter(|| native_29d8f0a2452f4ac8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29D8F0A2452F4AC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29d8f0a2452f4ac8(regime);
                    bencher.iter(|| rust_29d8f0a2452f4ac8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29D8F0A2452F4AC8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29d8f0a2452f4ac8(regime);
                    bencher.iter(|| reference_29d8f0a2452f4ac8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5A95756D296FD706.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5a95756d296fd706(regime);
                    bencher.iter(|| native_5a95756d296fd706(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5A95756D296FD706.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5a95756d296fd706(regime);
                    bencher.iter(|| rust_5a95756d296fd706(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A95756D296FD706.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a95756d296fd706(regime);
                    bencher.iter(|| reference_5a95756d296fd706(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F04B1F23733838D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f04b1f23733838d(regime);
                    bencher.iter(|| rust_5f04b1f23733838d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F04B1F23733838D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f04b1f23733838d(regime);
                    bencher.iter(|| reference_5f04b1f23733838d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_73F67E70CBE4DED0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_73f67e70cbe4ded0(regime);
                    bencher.iter(|| native_73f67e70cbe4ded0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_73F67E70CBE4DED0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_73f67e70cbe4ded0(regime);
                    bencher.iter(|| rust_73f67e70cbe4ded0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_73F67E70CBE4DED0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_73f67e70cbe4ded0(regime);
                    bencher.iter(|| reference_73f67e70cbe4ded0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E9E1A5D90FF503D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e9e1a5d90ff503d8(regime);
                    bencher.iter(|| native_e9e1a5d90ff503d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9E1A5D90FF503D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9e1a5d90ff503d8(regime);
                    bencher.iter(|| rust_e9e1a5d90ff503d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9E1A5D90FF503D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9e1a5d90ff503d8(regime);
                    bencher.iter(|| reference_e9e1a5d90ff503d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_20BE64B3C5548CA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_20be64b3c5548ca0(regime);
                    bencher.iter(|| native_20be64b3c5548ca0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20BE64B3C5548CA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20be64b3c5548ca0(regime);
                    bencher.iter(|| rust_20be64b3c5548ca0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20BE64B3C5548CA0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20be64b3c5548ca0(regime);
                    bencher.iter(|| reference_20be64b3c5548ca0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_85E42329190D350C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_85e42329190d350c(regime);
                    bencher.iter(|| rust_85e42329190d350c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85E42329190D350C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85e42329190d350c(regime);
                    bencher.iter(|| reference_85e42329190d350c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D77A3521340377EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d77a3521340377ee(regime);
                    bencher.iter(|| rust_d77a3521340377ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D77A3521340377EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d77a3521340377ee(regime);
                    bencher.iter(|| reference_d77a3521340377ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DB68262B4BE690F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_db68262b4be690f6(regime);
                    bencher.iter(|| native_db68262b4be690f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB68262B4BE690F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db68262b4be690f6(regime);
                    bencher.iter(|| rust_db68262b4be690f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB68262B4BE690F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db68262b4be690f6(regime);
                    bencher.iter(|| reference_db68262b4be690f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E4A6084B780CE2F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e4a6084b780ce2f3(regime);
                    bencher.iter(|| native_e4a6084b780ce2f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E4A6084B780CE2F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e4a6084b780ce2f3(regime);
                    bencher.iter(|| rust_e4a6084b780ce2f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E4A6084B780CE2F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e4a6084b780ce2f3(regime);
                    bencher.iter(|| reference_e4a6084b780ce2f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6EFCCA2716278062.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6efcca2716278062(regime);
                    bencher.iter(|| native_6efcca2716278062(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6EFCCA2716278062.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6efcca2716278062(regime);
                    bencher.iter(|| rust_6efcca2716278062(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6EFCCA2716278062.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6efcca2716278062(regime);
                    bencher.iter(|| reference_6efcca2716278062(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_E1D2EE1A37E0D939 , RUST_E1D2EE1A37E0D939 , REFERENCE_E1D2EE1A37E0D939 , NATIVE_0A17F7FD739AB18D , RUST_0A17F7FD739AB18D , REFERENCE_0A17F7FD739AB18D , NATIVE_18E23D3A5C3D8078 , RUST_18E23D3A5C3D8078 , REFERENCE_18E23D3A5C3D8078 , NATIVE_99B88EF0613D41AA , RUST_99B88EF0613D41AA , REFERENCE_99B88EF0613D41AA , NATIVE_DC33D1657035C69D , RUST_DC33D1657035C69D , REFERENCE_DC33D1657035C69D , NATIVE_A73A968BB18309D0 , RUST_A73A968BB18309D0 , REFERENCE_A73A968BB18309D0 , NATIVE_C10BBB76E504FD24 , RUST_C10BBB76E504FD24 , REFERENCE_C10BBB76E504FD24 , NATIVE_209FF2BF788356E1 , RUST_209FF2BF788356E1 , REFERENCE_209FF2BF788356E1 , NATIVE_8779F97B28506311 , RUST_8779F97B28506311 , REFERENCE_8779F97B28506311 , NATIVE_F7C11D8738CC6C8B , RUST_F7C11D8738CC6C8B , REFERENCE_F7C11D8738CC6C8B , NATIVE_5F3CFE9B9F7B5D79 , RUST_5F3CFE9B9F7B5D79 , REFERENCE_5F3CFE9B9F7B5D79 , NATIVE_11C6ECD13036145D , RUST_11C6ECD13036145D , REFERENCE_11C6ECD13036145D , NATIVE_DE607E38B5C3DF91 , RUST_DE607E38B5C3DF91 , REFERENCE_DE607E38B5C3DF91 , NATIVE_D55048826E74E6D7 , RUST_D55048826E74E6D7 , REFERENCE_D55048826E74E6D7 , NATIVE_A69210AC3F30EF1F , RUST_A69210AC3F30EF1F , REFERENCE_A69210AC3F30EF1F , NATIVE_8EB8C424C76A57D1 , RUST_8EB8C424C76A57D1 , REFERENCE_8EB8C424C76A57D1 , NATIVE_5AA03C0D8C7770CE , RUST_5AA03C0D8C7770CE , REFERENCE_5AA03C0D8C7770CE , NATIVE_211B976A49999444 , RUST_211B976A49999444 , REFERENCE_211B976A49999444 , NATIVE_CBDE9751AD0EB0A9 , RUST_CBDE9751AD0EB0A9 , REFERENCE_CBDE9751AD0EB0A9 , NATIVE_E2EECAA1B8051893 , RUST_E2EECAA1B8051893 , REFERENCE_E2EECAA1B8051893 , NATIVE_08EA743C3CDA362C , RUST_08EA743C3CDA362C , REFERENCE_08EA743C3CDA362C , NATIVE_29D8F0A2452F4AC8 , RUST_29D8F0A2452F4AC8 , REFERENCE_29D8F0A2452F4AC8 , NATIVE_5A95756D296FD706 , RUST_5A95756D296FD706 , REFERENCE_5A95756D296FD706 , RUST_5F04B1F23733838D , REFERENCE_5F04B1F23733838D , NATIVE_73F67E70CBE4DED0 , RUST_73F67E70CBE4DED0 , REFERENCE_73F67E70CBE4DED0 , NATIVE_E9E1A5D90FF503D8 , RUST_E9E1A5D90FF503D8 , REFERENCE_E9E1A5D90FF503D8 , NATIVE_20BE64B3C5548CA0 , RUST_20BE64B3C5548CA0 , REFERENCE_20BE64B3C5548CA0 , RUST_85E42329190D350C , REFERENCE_85E42329190D350C , RUST_D77A3521340377EE , REFERENCE_D77A3521340377EE , NATIVE_DB68262B4BE690F6 , RUST_DB68262B4BE690F6 , REFERENCE_DB68262B4BE690F6 , NATIVE_E4A6084B780CE2F3 , RUST_E4A6084B780CE2F3 , REFERENCE_E4A6084B780CE2F3 , NATIVE_6EFCCA2716278062 , RUST_6EFCCA2716278062 , REFERENCE_6EFCCA2716278062] , } , } ,);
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
