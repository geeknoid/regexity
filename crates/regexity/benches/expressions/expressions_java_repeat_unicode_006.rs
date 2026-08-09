//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_repeat_unicode_006";
regexity::regex!(Native0, "Password for \\'(.*)\\':\\s?", dialect = Java);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "Password for \\'(.*)\\':\\s?", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "Error validating server certificate for '(.*)':\\s?",
    dialect = Java
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "Error validating server certificate for '(.*)':\\s?",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "at [a-z].+\n", dialect = Java);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "at [a-z].+\n", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "<H[34].*>(.+?)</H[34]>", dialect = Java);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "<H[34].*>(.+?)</H[34]>", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "[$][0-9].*[$]", dialect = Java);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "[$][0-9].*[$]", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(?i)%1B\\[([0-9;]*)[a-zA-Z]", dialect = Java);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(?i)%1B\\[([0-9;]*)[a-zA-Z]", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "allow(?: |_)partial(?: |_)search(?: |_)results *= *(.+)",
    dialect = Java
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "allow(?: |_)partial(?: |_)search(?: |_)results *= *(.+)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "fetch(?: |_)size *= *(.+)", dialect = Java);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "fetch(?: |_)size *= *(.+)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "project(?: |_)routing *= *(.+)", dialect = Java);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "project(?: |_)routing *= *(.+)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "fetch(?: |_)separator *= *\"(.+)\"",
    dialect = Java
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "fetch(?: |_)separator *= *\"(.+)\"", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\{[^/]+?\\}", dialect = Java);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\{[^/]+?\\}", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "<[a-z]+[^>]*>", dialect = Java);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "<[a-z]+[^>]*>", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\{[0-9]+,choice,[^}]*}", dialect = Java);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\{[0-9]+,choice,[^}]*}", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "--type=[^ ]+", dialect = Java);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "--type=[^ ]+", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "component\\d+", dialect = Java);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "component\\d+", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "package\\s+[^\\s]+\\s+description",
    dialect = Java
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "package\\s+[^\\s]+\\s+description", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "<meta[^>]+\\s*charset=\"?([\\w\\-]*)\\s*\">",
    dialect = Java
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "<meta[^>]+\\s*charset=\"?([\\w\\-]*)\\s*\">",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "streamjob\\d+.jar", dialect = Java);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "streamjob\\d+.jar", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "#\\d+ \"(.*)\"(.*)", dialect = Java);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "#\\d+ \"(.*)\"(.*)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\$\\[\\p{Alpha}+]", dialect = Java);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\$\\[\\p{Alpha}+]", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "/\\p{Alpha}+:/", dialect = Java);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "/\\p{Alpha}+:/", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "__.+__", dialect = Java);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "__.+__", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\$\\{\\w+}", dialect = Java);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\$\\{\\w+}", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "file:/.+[.]jar", dialect = Java);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "file:/.+[.]jar", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "java\\.lang\\.Object\\.wait\\([^()]+\\)\\s+at javax\\.swing\\.TimerQueue\\.run",
    dialect = Java
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "java\\.lang\\.Object\\.wait\\([^()]+\\)\\s+at javax\\.swing\\.TimerQueue\\.run",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "java\\.lang\\.Object\\.wait\\([^()]+\\)\\s+at java\\.util\\.TimerThread\\.mainLoop",
    dialect = Java
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "java\\.lang\\.Object\\.wait\\([^()]+\\)\\s+at java\\.util\\.TimerThread\\.mainLoop",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "\\[INFO\\] --- .+-plugin:[^:]+:[^ ]+ \\(.+\\) @ .+ ---",
    dialect = Java
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "\\[INFO\\] --- .+-plugin:[^:]+:[^ ]+ \\(.+\\) @ .+ ---",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\\\u+[a-fA-F\\d]{4}", dialect = Java);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\\\u+[a-fA-F\\d]{4}", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "- parking to wait for {2}<(.+)>", dialect = Java);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "- parking to wait for {2}<(.+)>", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "<A.*?HREF=\"([^>\"]*)\"", dialect = Java);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "<A.*?HREF=\"([^>\"]*)\"", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "password=.*? ", dialect = Java);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "password=.*? ", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\$\\{.*?\\}", dialect = Java);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\$\\{.*?\\}", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 5074usize,
        id: "9783f0cb7fcd6d1e",
        pattern: "Password for \\'(.*)\\':\\s?",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/svn4idea/src/org/jetbrains/idea/svn/commandLine/TerminalUserNamePasswordModule.java",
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
        index: 4823usize,
        id: "edf915db66732a08",
        pattern: "Error validating server certificate for '(.*)':\\s?",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/svn4idea/src/org/jetbrains/idea/svn/commandLine/TerminalSslCertificateModule.java",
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
        index: 13086usize,
        id: "c08365316dda8299",
        pattern: "at [a-z].+\n",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/src/java/org/apache/cassandra/db/ColumnFamilyStore.java",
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
        index: 4295usize,
        id: "8a9d8c5241c282c9",
        pattern: "<H[34].*>(.+?)</H[34]>",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/java/java-impl/src/com/intellij/codeInsight/javadoc/JavaDocExternalFilter.java",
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
        index: 5352usize,
        id: "a801e895a7beb09b",
        pattern: "[$][0-9].*[$]",
        engine: "Java Pattern",
        url: "https://github.com/spotbugs/spotbugs/blob/9b8b60ca05dc2536724ab4940ac0421baa4881b1/spotbugs/src/main/java/edu/umd/cs/findbugs/detect/UnreadFields.java",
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
        index: 1428usize,
        id: "29c3237eb9122d51",
        pattern: "(?i)%1B\\[([0-9;]*)[a-zA-Z]",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/server-spi/src/main/java/org/keycloak/utils/StringUtil.java",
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
        index: 13059usize,
        id: "f6ef04f2b9da39c9",
        pattern: "allow(?: |_)partial(?: |_)search(?: |_)results *= *(.+)",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/sql/sql-cli/src/main/java/org/elasticsearch/xpack/sql/cli/command/AllowPartialResultsCliCommand.java",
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
        index: 13270usize,
        id: "0ee582bc39998b8a",
        pattern: "fetch(?: |_)size *= *(.+)",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/sql/sql-cli/src/main/java/org/elasticsearch/xpack/sql/cli/command/FetchSizeCliCommand.java",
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
        index: 13665usize,
        id: "7a40d61f0fb2396c",
        pattern: "project(?: |_)routing *= *(.+)",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/sql/sql-cli/src/main/java/org/elasticsearch/xpack/sql/cli/command/ProjectRoutingCliCommand.java",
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
        index: 13269usize,
        id: "c736357750344278",
        pattern: "fetch(?: |_)separator *= *\"(.+)\"",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/sql/sql-cli/src/main/java/org/elasticsearch/xpack/sql/cli/command/FetchSeparatorCliCommand.java",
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
        index: 8490usize,
        id: "9421fe10b42d5400",
        pattern: "\\{[^/]+?\\}",
        engine: "Java Pattern",
        url: "https://github.com/spring-projects/spring-framework/blob/b28569119fe7193adb4035d156b00b701c810a89/spring-core/src/main/java/org/springframework/util/AntPathMatcher.java",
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
        index: 4315usize,
        id: "b51c32ddc382f2d8",
        pattern: "<[a-z]+[^>]*>",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/misc/theme-verifier/src/main/java/org/keycloak/themeverifier/VerifyMessageProperties.java",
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
        index: 8487usize,
        id: "d296a5a56266a7ea",
        pattern: "\\{[0-9]+,choice,[^}]*}",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/misc/theme-verifier/src/main/java/org/keycloak/themeverifier/VerifyMessageProperties.java",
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
        index: 3343usize,
        id: "d21776fd1dcac715",
        pattern: "--type=[^ ]+",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/ui.jcef/jcef/TestUtils.java",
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
        index: 13160usize,
        id: "fbaacc0ac4a1f6a1",
        pattern: "component\\d+",
        engine: "Kotlin Regex (Java Pattern)",
        url: "https://github.com/detekt/detekt/blob/c2c51eabd00d0baa49ce4dd378c6f805c5b379f5/detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/UnusedImport.kt",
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
        index: 13622usize,
        id: "3228f40837299957",
        pattern: "package\\s+[^\\s]+\\s+description",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/java/java-impl/src/com/intellij/codeInsight/javadoc/JavaDocExternalFilter.java",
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
        index: 4424usize,
        id: "4bea5bce62f9c600",
        pattern: "<meta[^>]+\\s*charset=\"?([\\w\\-]*)\\s*\">",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/lang-impl/src/com/intellij/codeInsight/documentation/AbstractExternalFilter.java",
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
        index: 13773usize,
        id: "eae8e58c1766f496",
        pattern: "streamjob\\d+.jar",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-tools/hadoop-rumen/src/main/java/org/apache/hadoop/tools/rumen/HadoopLogsAnalyzer.java",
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
        index: 329usize,
        id: "f6f5b1e35050c343",
        pattern: "#\\d+ \"(.*)\"(.*)",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/threadDumpParser/src/com/intellij/threadDumpParser/ThreadDumpParser.java",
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
        index: 6298usize,
        id: "41981ebbffa3635a",
        pattern: "\\$\\[\\p{Alpha}+]",
        engine: "Java Pattern",
        url: "https://github.com/spring-projects/spring-framework/blob/b28569119fe7193adb4035d156b00b701c810a89/spring-aop/src/main/java/org/springframework/aop/interceptor/CustomizableTraceInterceptor.java",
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
        index: 3611usize,
        id: "8387e3c01487f44a",
        pattern: "/\\p{Alpha}+:/",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/flink-core/src/main/java/org/apache/flink/core/fs/Path.java",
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
        index: 12995usize,
        id: "91d6c60c9c7fdeca",
        pattern: "__.+__",
        engine: "Java Pattern",
        url: "https://github.com/apache/kafka/blob/74e37d733b9515823c5100ce30ad1211f25a6b3f/streams/src/main/java/org/apache/kafka/streams/processor/internals/StateDirectory.java",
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
        index: 6320usize,
        id: "cadd0e6a475ac4c9",
        pattern: "\\$\\{\\w+}",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/SarifLogger.java",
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
        index: 13273usize,
        id: "d8528863a9bb31ae",
        pattern: "file:/.+[.]jar",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/jenkins/security/ClassFilterImpl.java",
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
        index: 13492usize,
        id: "5c75c23bba60a816",
        pattern: "java\\.lang\\.Object\\.wait\\([^()]+\\)\\s+at javax\\.swing\\.TimerQueue\\.run",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/threadDumpParser/src/com/intellij/threadDumpParser/ThreadDumpParser.java",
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
        index: 13491usize,
        id: "db6dfc9c27dc425b",
        pattern: "java\\.lang\\.Object\\.wait\\([^()]+\\)\\s+at java\\.util\\.TimerThread\\.mainLoop",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/threadDumpParser/src/com/intellij/threadDumpParser/ThreadDumpParser.java",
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
        index: 7388usize,
        id: "6f12f67e7c30b9d7",
        pattern: "\\[INFO\\] --- .+-plugin:[^:]+:[^ ]+ \\(.+\\) @ .+ ---",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/tasks/_maven/Maven3MojoNote.java",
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
        index: 7542usize,
        id: "dab4fe995da0c519",
        pattern: "\\\\u+[a-fA-F\\d]{4}",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/AvoidEscapedUnicodeCharactersCheck.java",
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
        index: 3293usize,
        id: "df3c419fb95de055",
        pattern: "- parking to wait for {2}<(.+)>",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/threadDumpParser/src/com/intellij/threadDumpParser/ThreadDumpParser.java",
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
        index: 4291usize,
        id: "a74b09db0c08aad2",
        pattern: "<A.*?HREF=\"([^>\"]*)\"",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/java/java-impl/src/com/intellij/codeInsight/javadoc/JavaDocExternalFilter.java",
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
        index: 13629usize,
        id: "1e5cff738f64d9d4",
        pattern: "password=.*? ",
        engine: "Java Pattern",
        url: "https://github.com/apache/cassandra/blob/d02415d0bd9fc520fa1ec17e1c07a6c18f8e1938/tools/stress/src/org/apache/cassandra/stress/StressGraph.java",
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
        index: 6317usize,
        id: "5e5c31b498d8c682",
        pattern: "\\$\\{.*?\\}",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/inference/src/main/java/org/elasticsearch/xpack/inference/common/ValidatingSubstitutor.java",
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
    fn setup_native_9783f0cb7fcd6d1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9783F0CB7FCD6D1E,
        GROUP_NAME,
        "count_java_password_for_s_9783f0cb7fcd6d1e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9783f0cb7fcd6d1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9783f0cb7fcd6d1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9783f0cb7fcd6d1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9783f0cb7fcd6d1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9783f0cb7fcd6d1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9783f0cb7fcd6d1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9783f0cb7fcd6d1e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9783f0cb7fcd6d1e)]
    #[bench::space_run(args = (8usize), setup = setup_native_9783f0cb7fcd6d1e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9783f0cb7fcd6d1e)]
    #[bench::alternating(args = (10usize), setup = setup_native_9783f0cb7fcd6d1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9783f0cb7fcd6d1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9783f0cb7fcd6d1e)]
    fn native_9783f0cb7fcd6d1e(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9783f0cb7fcd6d1e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9783f0cb7fcd6d1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9783F0CB7FCD6D1E,
        GROUP_NAME,
        "count_rust_password_for_s_9783f0cb7fcd6d1e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9783f0cb7fcd6d1e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9783f0cb7fcd6d1e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9783f0cb7fcd6d1e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9783f0cb7fcd6d1e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9783f0cb7fcd6d1e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9783f0cb7fcd6d1e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9783f0cb7fcd6d1e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9783f0cb7fcd6d1e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9783f0cb7fcd6d1e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9783f0cb7fcd6d1e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9783f0cb7fcd6d1e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9783f0cb7fcd6d1e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9783f0cb7fcd6d1e)]
    fn rust_9783f0cb7fcd6d1e(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9783f0cb7fcd6d1e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9783f0cb7fcd6d1e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9783F0CB7FCD6D1E,
        GROUP_NAME,
        "count_rust_password_for_s_9783f0cb7fcd6d1e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9783f0cb7fcd6d1e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9783f0cb7fcd6d1e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9783f0cb7fcd6d1e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9783f0cb7fcd6d1e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9783f0cb7fcd6d1e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9783f0cb7fcd6d1e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9783f0cb7fcd6d1e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9783f0cb7fcd6d1e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9783f0cb7fcd6d1e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9783f0cb7fcd6d1e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9783f0cb7fcd6d1e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9783f0cb7fcd6d1e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9783f0cb7fcd6d1e)]
    fn reference_9783f0cb7fcd6d1e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9783f0cb7fcd6d1e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_edf915db66732a08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EDF915DB66732A08,
        GROUP_NAME,
        "count_java_error_validating_server_cert_edf915db66732a08"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_edf915db66732a08)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_edf915db66732a08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_edf915db66732a08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_edf915db66732a08)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_edf915db66732a08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_edf915db66732a08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_edf915db66732a08)]
    #[bench::zero_run(args = (7usize), setup = setup_native_edf915db66732a08)]
    #[bench::space_run(args = (8usize), setup = setup_native_edf915db66732a08)]
    #[bench::newline_run(args = (9usize), setup = setup_native_edf915db66732a08)]
    #[bench::alternating(args = (10usize), setup = setup_native_edf915db66732a08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_edf915db66732a08)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_edf915db66732a08)]
    fn native_edf915db66732a08(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_edf915db66732a08"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_edf915db66732a08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EDF915DB66732A08,
        GROUP_NAME,
        "count_rust_error_validating_server_cert_edf915db66732a08"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_edf915db66732a08)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_edf915db66732a08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_edf915db66732a08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_edf915db66732a08)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_edf915db66732a08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_edf915db66732a08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_edf915db66732a08)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_edf915db66732a08)]
    #[bench::space_run(args = (8usize), setup = setup_rust_edf915db66732a08)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_edf915db66732a08)]
    #[bench::alternating(args = (10usize), setup = setup_rust_edf915db66732a08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_edf915db66732a08)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_edf915db66732a08)]
    fn rust_edf915db66732a08(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_edf915db66732a08"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_edf915db66732a08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EDF915DB66732A08,
        GROUP_NAME,
        "count_rust_error_validating_server_cert_edf915db66732a08"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_edf915db66732a08)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_edf915db66732a08)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_edf915db66732a08)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_edf915db66732a08)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_edf915db66732a08)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_edf915db66732a08)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_edf915db66732a08)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_edf915db66732a08)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_edf915db66732a08)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_edf915db66732a08)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_edf915db66732a08)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_edf915db66732a08)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_edf915db66732a08)]
    fn reference_edf915db66732a08(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_edf915db66732a08"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c08365316dda8299(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C08365316DDA8299,
        GROUP_NAME,
        "count_java_at_a_z_c08365316dda8299"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c08365316dda8299)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c08365316dda8299)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c08365316dda8299)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c08365316dda8299)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c08365316dda8299)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c08365316dda8299)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c08365316dda8299)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c08365316dda8299)]
    #[bench::space_run(args = (8usize), setup = setup_native_c08365316dda8299)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c08365316dda8299)]
    #[bench::alternating(args = (10usize), setup = setup_native_c08365316dda8299)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c08365316dda8299)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c08365316dda8299)]
    fn native_c08365316dda8299(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c08365316dda8299"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c08365316dda8299(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C08365316DDA8299,
        GROUP_NAME,
        "count_rust_at_a_z_c08365316dda8299"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c08365316dda8299)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c08365316dda8299)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c08365316dda8299)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c08365316dda8299)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c08365316dda8299)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c08365316dda8299)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c08365316dda8299)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c08365316dda8299)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c08365316dda8299)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c08365316dda8299)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c08365316dda8299)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c08365316dda8299)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c08365316dda8299)]
    fn rust_c08365316dda8299(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c08365316dda8299"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c08365316dda8299(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C08365316DDA8299,
        GROUP_NAME,
        "count_rust_at_a_z_c08365316dda8299"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c08365316dda8299)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c08365316dda8299)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c08365316dda8299)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c08365316dda8299)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c08365316dda8299)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c08365316dda8299)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c08365316dda8299)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c08365316dda8299)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c08365316dda8299)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c08365316dda8299)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c08365316dda8299)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c08365316dda8299)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c08365316dda8299)]
    fn reference_c08365316dda8299(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c08365316dda8299"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8a9d8c5241c282c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8A9D8C5241C282C9,
        GROUP_NAME,
        "count_java_h_34_h_34_8a9d8c5241c282c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8a9d8c5241c282c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8a9d8c5241c282c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8a9d8c5241c282c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8a9d8c5241c282c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8a9d8c5241c282c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8a9d8c5241c282c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8a9d8c5241c282c9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8a9d8c5241c282c9)]
    #[bench::space_run(args = (8usize), setup = setup_native_8a9d8c5241c282c9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8a9d8c5241c282c9)]
    #[bench::alternating(args = (10usize), setup = setup_native_8a9d8c5241c282c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8a9d8c5241c282c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8a9d8c5241c282c9)]
    fn native_8a9d8c5241c282c9(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8a9d8c5241c282c9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8a9d8c5241c282c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8A9D8C5241C282C9,
        GROUP_NAME,
        "count_rust_h_34_h_34_8a9d8c5241c282c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8a9d8c5241c282c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8a9d8c5241c282c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8a9d8c5241c282c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8a9d8c5241c282c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8a9d8c5241c282c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8a9d8c5241c282c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8a9d8c5241c282c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8a9d8c5241c282c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8a9d8c5241c282c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8a9d8c5241c282c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8a9d8c5241c282c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8a9d8c5241c282c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8a9d8c5241c282c9)]
    fn rust_8a9d8c5241c282c9(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8a9d8c5241c282c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8a9d8c5241c282c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8A9D8C5241C282C9,
        GROUP_NAME,
        "count_rust_h_34_h_34_8a9d8c5241c282c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8a9d8c5241c282c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8a9d8c5241c282c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8a9d8c5241c282c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8a9d8c5241c282c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8a9d8c5241c282c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8a9d8c5241c282c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8a9d8c5241c282c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8a9d8c5241c282c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8a9d8c5241c282c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8a9d8c5241c282c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8a9d8c5241c282c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8a9d8c5241c282c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8a9d8c5241c282c9)]
    fn reference_8a9d8c5241c282c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8a9d8c5241c282c9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a801e895a7beb09b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_A801E895A7BEB09B, GROUP_NAME, "count_java_0_9_a801e895a7beb09b")]
    #[bench::empty(args = (0usize), setup = setup_native_a801e895a7beb09b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a801e895a7beb09b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a801e895a7beb09b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a801e895a7beb09b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a801e895a7beb09b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a801e895a7beb09b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a801e895a7beb09b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a801e895a7beb09b)]
    #[bench::space_run(args = (8usize), setup = setup_native_a801e895a7beb09b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a801e895a7beb09b)]
    #[bench::alternating(args = (10usize), setup = setup_native_a801e895a7beb09b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a801e895a7beb09b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a801e895a7beb09b)]
    fn native_a801e895a7beb09b(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a801e895a7beb09b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a801e895a7beb09b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A801E895A7BEB09B, GROUP_NAME, "count_rust_0_9_a801e895a7beb09b")]
    #[bench::empty(args = (0usize), setup = setup_rust_a801e895a7beb09b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a801e895a7beb09b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a801e895a7beb09b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a801e895a7beb09b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a801e895a7beb09b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a801e895a7beb09b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a801e895a7beb09b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a801e895a7beb09b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a801e895a7beb09b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a801e895a7beb09b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a801e895a7beb09b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a801e895a7beb09b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a801e895a7beb09b)]
    fn rust_a801e895a7beb09b(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a801e895a7beb09b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a801e895a7beb09b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A801E895A7BEB09B,
        GROUP_NAME,
        "count_rust_0_9_a801e895a7beb09b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a801e895a7beb09b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a801e895a7beb09b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a801e895a7beb09b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a801e895a7beb09b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a801e895a7beb09b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a801e895a7beb09b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a801e895a7beb09b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a801e895a7beb09b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a801e895a7beb09b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a801e895a7beb09b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a801e895a7beb09b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a801e895a7beb09b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a801e895a7beb09b)]
    fn reference_a801e895a7beb09b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a801e895a7beb09b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_29c3237eb9122d51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_29C3237EB9122D51,
        GROUP_NAME,
        "count_rust_i_1b_0_9_29c3237eb9122d51"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_29c3237eb9122d51)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_29c3237eb9122d51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_29c3237eb9122d51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_29c3237eb9122d51)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_29c3237eb9122d51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_29c3237eb9122d51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_29c3237eb9122d51)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_29c3237eb9122d51)]
    #[bench::space_run(args = (8usize), setup = setup_rust_29c3237eb9122d51)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_29c3237eb9122d51)]
    #[bench::alternating(args = (10usize), setup = setup_rust_29c3237eb9122d51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_29c3237eb9122d51)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_29c3237eb9122d51)]
    fn rust_29c3237eb9122d51(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_29c3237eb9122d51"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_29c3237eb9122d51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_29C3237EB9122D51,
        GROUP_NAME,
        "count_rust_i_1b_0_9_29c3237eb9122d51"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_29c3237eb9122d51)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_29c3237eb9122d51)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_29c3237eb9122d51)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_29c3237eb9122d51)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_29c3237eb9122d51)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_29c3237eb9122d51)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_29c3237eb9122d51)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_29c3237eb9122d51)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_29c3237eb9122d51)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_29c3237eb9122d51)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_29c3237eb9122d51)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_29c3237eb9122d51)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_29c3237eb9122d51)]
    fn reference_29c3237eb9122d51(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_29c3237eb9122d51"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f6ef04f2b9da39c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F6EF04F2B9DA39C9,
        GROUP_NAME,
        "count_java_allow_partial_search_results_f6ef04f2b9da39c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f6ef04f2b9da39c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f6ef04f2b9da39c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f6ef04f2b9da39c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f6ef04f2b9da39c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f6ef04f2b9da39c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f6ef04f2b9da39c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f6ef04f2b9da39c9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f6ef04f2b9da39c9)]
    #[bench::space_run(args = (8usize), setup = setup_native_f6ef04f2b9da39c9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f6ef04f2b9da39c9)]
    #[bench::alternating(args = (10usize), setup = setup_native_f6ef04f2b9da39c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f6ef04f2b9da39c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f6ef04f2b9da39c9)]
    fn native_f6ef04f2b9da39c9(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f6ef04f2b9da39c9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6ef04f2b9da39c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F6EF04F2B9DA39C9,
        GROUP_NAME,
        "count_rust_allow_partial_search_results_f6ef04f2b9da39c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f6ef04f2b9da39c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6ef04f2b9da39c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6ef04f2b9da39c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6ef04f2b9da39c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6ef04f2b9da39c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6ef04f2b9da39c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6ef04f2b9da39c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6ef04f2b9da39c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6ef04f2b9da39c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6ef04f2b9da39c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6ef04f2b9da39c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6ef04f2b9da39c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6ef04f2b9da39c9)]
    fn rust_f6ef04f2b9da39c9(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6ef04f2b9da39c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6ef04f2b9da39c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6EF04F2B9DA39C9,
        GROUP_NAME,
        "count_rust_allow_partial_search_results_f6ef04f2b9da39c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6ef04f2b9da39c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6ef04f2b9da39c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6ef04f2b9da39c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6ef04f2b9da39c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6ef04f2b9da39c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6ef04f2b9da39c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6ef04f2b9da39c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6ef04f2b9da39c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6ef04f2b9da39c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6ef04f2b9da39c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6ef04f2b9da39c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6ef04f2b9da39c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6ef04f2b9da39c9)]
    fn reference_f6ef04f2b9da39c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6ef04f2b9da39c9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0ee582bc39998b8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0EE582BC39998B8A,
        GROUP_NAME,
        "count_java_fetch_size_0ee582bc39998b8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0ee582bc39998b8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0ee582bc39998b8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0ee582bc39998b8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0ee582bc39998b8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0ee582bc39998b8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0ee582bc39998b8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0ee582bc39998b8a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0ee582bc39998b8a)]
    #[bench::space_run(args = (8usize), setup = setup_native_0ee582bc39998b8a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0ee582bc39998b8a)]
    #[bench::alternating(args = (10usize), setup = setup_native_0ee582bc39998b8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0ee582bc39998b8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0ee582bc39998b8a)]
    fn native_0ee582bc39998b8a(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0ee582bc39998b8a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0ee582bc39998b8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0EE582BC39998B8A,
        GROUP_NAME,
        "count_rust_fetch_size_0ee582bc39998b8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0ee582bc39998b8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0ee582bc39998b8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0ee582bc39998b8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0ee582bc39998b8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0ee582bc39998b8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0ee582bc39998b8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0ee582bc39998b8a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0ee582bc39998b8a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0ee582bc39998b8a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0ee582bc39998b8a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0ee582bc39998b8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0ee582bc39998b8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0ee582bc39998b8a)]
    fn rust_0ee582bc39998b8a(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0ee582bc39998b8a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ee582bc39998b8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0EE582BC39998B8A,
        GROUP_NAME,
        "count_rust_fetch_size_0ee582bc39998b8a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ee582bc39998b8a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ee582bc39998b8a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ee582bc39998b8a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ee582bc39998b8a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ee582bc39998b8a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ee582bc39998b8a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ee582bc39998b8a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ee582bc39998b8a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ee582bc39998b8a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ee582bc39998b8a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ee582bc39998b8a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ee582bc39998b8a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ee582bc39998b8a)]
    fn reference_0ee582bc39998b8a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ee582bc39998b8a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a40d61f0fb2396c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A40D61F0FB2396C,
        GROUP_NAME,
        "count_java_project_routing_7a40d61f0fb2396c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a40d61f0fb2396c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a40d61f0fb2396c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a40d61f0fb2396c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a40d61f0fb2396c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a40d61f0fb2396c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a40d61f0fb2396c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a40d61f0fb2396c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a40d61f0fb2396c)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a40d61f0fb2396c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a40d61f0fb2396c)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a40d61f0fb2396c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a40d61f0fb2396c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a40d61f0fb2396c)]
    fn native_7a40d61f0fb2396c(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a40d61f0fb2396c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a40d61f0fb2396c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A40D61F0FB2396C,
        GROUP_NAME,
        "count_rust_project_routing_7a40d61f0fb2396c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a40d61f0fb2396c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a40d61f0fb2396c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a40d61f0fb2396c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a40d61f0fb2396c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a40d61f0fb2396c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a40d61f0fb2396c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a40d61f0fb2396c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a40d61f0fb2396c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a40d61f0fb2396c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a40d61f0fb2396c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a40d61f0fb2396c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a40d61f0fb2396c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a40d61f0fb2396c)]
    fn rust_7a40d61f0fb2396c(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a40d61f0fb2396c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a40d61f0fb2396c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A40D61F0FB2396C,
        GROUP_NAME,
        "count_rust_project_routing_7a40d61f0fb2396c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a40d61f0fb2396c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a40d61f0fb2396c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a40d61f0fb2396c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a40d61f0fb2396c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a40d61f0fb2396c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a40d61f0fb2396c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a40d61f0fb2396c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a40d61f0fb2396c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a40d61f0fb2396c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a40d61f0fb2396c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a40d61f0fb2396c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a40d61f0fb2396c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a40d61f0fb2396c)]
    fn reference_7a40d61f0fb2396c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a40d61f0fb2396c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c736357750344278(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C736357750344278,
        GROUP_NAME,
        "count_java_fetch_separator_c736357750344278"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c736357750344278)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c736357750344278)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c736357750344278)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c736357750344278)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c736357750344278)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c736357750344278)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c736357750344278)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c736357750344278)]
    #[bench::space_run(args = (8usize), setup = setup_native_c736357750344278)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c736357750344278)]
    #[bench::alternating(args = (10usize), setup = setup_native_c736357750344278)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c736357750344278)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c736357750344278)]
    fn native_c736357750344278(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c736357750344278"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c736357750344278(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C736357750344278,
        GROUP_NAME,
        "count_rust_fetch_separator_c736357750344278"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c736357750344278)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c736357750344278)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c736357750344278)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c736357750344278)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c736357750344278)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c736357750344278)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c736357750344278)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c736357750344278)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c736357750344278)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c736357750344278)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c736357750344278)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c736357750344278)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c736357750344278)]
    fn rust_c736357750344278(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c736357750344278"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c736357750344278(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C736357750344278,
        GROUP_NAME,
        "count_rust_fetch_separator_c736357750344278"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c736357750344278)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c736357750344278)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c736357750344278)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c736357750344278)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c736357750344278)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c736357750344278)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c736357750344278)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c736357750344278)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c736357750344278)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c736357750344278)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c736357750344278)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c736357750344278)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c736357750344278)]
    fn reference_c736357750344278(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c736357750344278"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9421fe10b42d5400(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9421FE10B42D5400,
        GROUP_NAME,
        "count_rust_pattern_9421fe10b42d5400"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9421fe10b42d5400)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9421fe10b42d5400)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9421fe10b42d5400)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9421fe10b42d5400)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9421fe10b42d5400)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9421fe10b42d5400)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9421fe10b42d5400)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9421fe10b42d5400)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9421fe10b42d5400)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9421fe10b42d5400)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9421fe10b42d5400)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9421fe10b42d5400)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9421fe10b42d5400)]
    fn rust_9421fe10b42d5400(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9421fe10b42d5400"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9421fe10b42d5400(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9421FE10B42D5400,
        GROUP_NAME,
        "count_rust_pattern_9421fe10b42d5400"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9421fe10b42d5400)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9421fe10b42d5400)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9421fe10b42d5400)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9421fe10b42d5400)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9421fe10b42d5400)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9421fe10b42d5400)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9421fe10b42d5400)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9421fe10b42d5400)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9421fe10b42d5400)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9421fe10b42d5400)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9421fe10b42d5400)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9421fe10b42d5400)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9421fe10b42d5400)]
    fn reference_9421fe10b42d5400(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9421fe10b42d5400"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b51c32ddc382f2d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B51C32DDC382F2D8, GROUP_NAME, "count_rust_a_z_b51c32ddc382f2d8")]
    #[bench::empty(args = (0usize), setup = setup_rust_b51c32ddc382f2d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b51c32ddc382f2d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b51c32ddc382f2d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b51c32ddc382f2d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b51c32ddc382f2d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b51c32ddc382f2d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b51c32ddc382f2d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b51c32ddc382f2d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b51c32ddc382f2d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b51c32ddc382f2d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b51c32ddc382f2d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b51c32ddc382f2d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b51c32ddc382f2d8)]
    fn rust_b51c32ddc382f2d8(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b51c32ddc382f2d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b51c32ddc382f2d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B51C32DDC382F2D8,
        GROUP_NAME,
        "count_rust_a_z_b51c32ddc382f2d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b51c32ddc382f2d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b51c32ddc382f2d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b51c32ddc382f2d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b51c32ddc382f2d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b51c32ddc382f2d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b51c32ddc382f2d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b51c32ddc382f2d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b51c32ddc382f2d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b51c32ddc382f2d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b51c32ddc382f2d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b51c32ddc382f2d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b51c32ddc382f2d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b51c32ddc382f2d8)]
    fn reference_b51c32ddc382f2d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b51c32ddc382f2d8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d296a5a56266a7ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D296A5A56266A7EA,
        GROUP_NAME,
        "count_rust_0_9_choice_d296a5a56266a7ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d296a5a56266a7ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d296a5a56266a7ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d296a5a56266a7ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d296a5a56266a7ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d296a5a56266a7ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d296a5a56266a7ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d296a5a56266a7ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d296a5a56266a7ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d296a5a56266a7ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d296a5a56266a7ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d296a5a56266a7ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d296a5a56266a7ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d296a5a56266a7ea)]
    fn rust_d296a5a56266a7ea(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d296a5a56266a7ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d296a5a56266a7ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D296A5A56266A7EA,
        GROUP_NAME,
        "count_rust_0_9_choice_d296a5a56266a7ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d296a5a56266a7ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d296a5a56266a7ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d296a5a56266a7ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d296a5a56266a7ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d296a5a56266a7ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d296a5a56266a7ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d296a5a56266a7ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d296a5a56266a7ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d296a5a56266a7ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d296a5a56266a7ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d296a5a56266a7ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d296a5a56266a7ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d296a5a56266a7ea)]
    fn reference_d296a5a56266a7ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d296a5a56266a7ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d21776fd1dcac715(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D21776FD1DCAC715, GROUP_NAME, "count_rust_type_d21776fd1dcac715")]
    #[bench::empty(args = (0usize), setup = setup_rust_d21776fd1dcac715)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d21776fd1dcac715)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d21776fd1dcac715)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d21776fd1dcac715)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d21776fd1dcac715)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d21776fd1dcac715)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d21776fd1dcac715)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d21776fd1dcac715)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d21776fd1dcac715)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d21776fd1dcac715)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d21776fd1dcac715)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d21776fd1dcac715)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d21776fd1dcac715)]
    fn rust_d21776fd1dcac715(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d21776fd1dcac715"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d21776fd1dcac715(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D21776FD1DCAC715,
        GROUP_NAME,
        "count_rust_type_d21776fd1dcac715"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d21776fd1dcac715)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d21776fd1dcac715)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d21776fd1dcac715)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d21776fd1dcac715)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d21776fd1dcac715)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d21776fd1dcac715)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d21776fd1dcac715)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d21776fd1dcac715)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d21776fd1dcac715)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d21776fd1dcac715)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d21776fd1dcac715)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d21776fd1dcac715)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d21776fd1dcac715)]
    fn reference_d21776fd1dcac715(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d21776fd1dcac715"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fbaacc0ac4a1f6a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FBAACC0AC4A1F6A1,
        GROUP_NAME,
        "count_java_component_d_fbaacc0ac4a1f6a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fbaacc0ac4a1f6a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fbaacc0ac4a1f6a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fbaacc0ac4a1f6a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fbaacc0ac4a1f6a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fbaacc0ac4a1f6a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fbaacc0ac4a1f6a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fbaacc0ac4a1f6a1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fbaacc0ac4a1f6a1)]
    #[bench::space_run(args = (8usize), setup = setup_native_fbaacc0ac4a1f6a1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fbaacc0ac4a1f6a1)]
    #[bench::alternating(args = (10usize), setup = setup_native_fbaacc0ac4a1f6a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fbaacc0ac4a1f6a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fbaacc0ac4a1f6a1)]
    fn native_fbaacc0ac4a1f6a1(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fbaacc0ac4a1f6a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fbaacc0ac4a1f6a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FBAACC0AC4A1F6A1,
        GROUP_NAME,
        "count_rust_component_d_fbaacc0ac4a1f6a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fbaacc0ac4a1f6a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fbaacc0ac4a1f6a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fbaacc0ac4a1f6a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fbaacc0ac4a1f6a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fbaacc0ac4a1f6a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fbaacc0ac4a1f6a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fbaacc0ac4a1f6a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fbaacc0ac4a1f6a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fbaacc0ac4a1f6a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fbaacc0ac4a1f6a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fbaacc0ac4a1f6a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fbaacc0ac4a1f6a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fbaacc0ac4a1f6a1)]
    fn rust_fbaacc0ac4a1f6a1(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fbaacc0ac4a1f6a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fbaacc0ac4a1f6a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FBAACC0AC4A1F6A1,
        GROUP_NAME,
        "count_rust_component_d_fbaacc0ac4a1f6a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fbaacc0ac4a1f6a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fbaacc0ac4a1f6a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fbaacc0ac4a1f6a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fbaacc0ac4a1f6a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fbaacc0ac4a1f6a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fbaacc0ac4a1f6a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fbaacc0ac4a1f6a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fbaacc0ac4a1f6a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fbaacc0ac4a1f6a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fbaacc0ac4a1f6a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fbaacc0ac4a1f6a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fbaacc0ac4a1f6a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fbaacc0ac4a1f6a1)]
    fn reference_fbaacc0ac4a1f6a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fbaacc0ac4a1f6a1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3228f40837299957(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3228F40837299957,
        GROUP_NAME,
        "count_java_package_s_s_s_3228f40837299957"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3228f40837299957)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3228f40837299957)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3228f40837299957)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3228f40837299957)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3228f40837299957)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3228f40837299957)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3228f40837299957)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3228f40837299957)]
    #[bench::space_run(args = (8usize), setup = setup_native_3228f40837299957)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3228f40837299957)]
    #[bench::alternating(args = (10usize), setup = setup_native_3228f40837299957)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3228f40837299957)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3228f40837299957)]
    fn native_3228f40837299957(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3228f40837299957"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3228f40837299957(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3228F40837299957,
        GROUP_NAME,
        "count_rust_package_s_s_s_3228f40837299957"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3228f40837299957)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3228f40837299957)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3228f40837299957)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3228f40837299957)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3228f40837299957)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3228f40837299957)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3228f40837299957)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3228f40837299957)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3228f40837299957)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3228f40837299957)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3228f40837299957)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3228f40837299957)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3228f40837299957)]
    fn rust_3228f40837299957(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3228f40837299957"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3228f40837299957(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3228F40837299957,
        GROUP_NAME,
        "count_rust_package_s_s_s_3228f40837299957"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3228f40837299957)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3228f40837299957)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3228f40837299957)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3228f40837299957)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3228f40837299957)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3228f40837299957)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3228f40837299957)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3228f40837299957)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3228f40837299957)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3228f40837299957)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3228f40837299957)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3228f40837299957)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3228f40837299957)]
    fn reference_3228f40837299957(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3228f40837299957"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4bea5bce62f9c600(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4BEA5BCE62F9C600,
        GROUP_NAME,
        "count_java_meta_s_charset_w_4bea5bce62f9c600"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4bea5bce62f9c600)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4bea5bce62f9c600)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4bea5bce62f9c600)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4bea5bce62f9c600)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4bea5bce62f9c600)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4bea5bce62f9c600)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4bea5bce62f9c600)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4bea5bce62f9c600)]
    #[bench::space_run(args = (8usize), setup = setup_native_4bea5bce62f9c600)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4bea5bce62f9c600)]
    #[bench::alternating(args = (10usize), setup = setup_native_4bea5bce62f9c600)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4bea5bce62f9c600)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4bea5bce62f9c600)]
    fn native_4bea5bce62f9c600(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4bea5bce62f9c600"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4bea5bce62f9c600(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4BEA5BCE62F9C600,
        GROUP_NAME,
        "count_rust_meta_s_charset_w_4bea5bce62f9c600"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4bea5bce62f9c600)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4bea5bce62f9c600)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4bea5bce62f9c600)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4bea5bce62f9c600)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4bea5bce62f9c600)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4bea5bce62f9c600)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4bea5bce62f9c600)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4bea5bce62f9c600)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4bea5bce62f9c600)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4bea5bce62f9c600)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4bea5bce62f9c600)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4bea5bce62f9c600)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4bea5bce62f9c600)]
    fn rust_4bea5bce62f9c600(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4bea5bce62f9c600"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4bea5bce62f9c600(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4BEA5BCE62F9C600,
        GROUP_NAME,
        "count_rust_meta_s_charset_w_4bea5bce62f9c600"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4bea5bce62f9c600)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4bea5bce62f9c600)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4bea5bce62f9c600)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4bea5bce62f9c600)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4bea5bce62f9c600)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4bea5bce62f9c600)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4bea5bce62f9c600)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4bea5bce62f9c600)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4bea5bce62f9c600)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4bea5bce62f9c600)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4bea5bce62f9c600)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4bea5bce62f9c600)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4bea5bce62f9c600)]
    fn reference_4bea5bce62f9c600(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4bea5bce62f9c600"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eae8e58c1766f496(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EAE8E58C1766F496,
        GROUP_NAME,
        "count_java_streamjob_d_jar_eae8e58c1766f496"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eae8e58c1766f496)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eae8e58c1766f496)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eae8e58c1766f496)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eae8e58c1766f496)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eae8e58c1766f496)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eae8e58c1766f496)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eae8e58c1766f496)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eae8e58c1766f496)]
    #[bench::space_run(args = (8usize), setup = setup_native_eae8e58c1766f496)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eae8e58c1766f496)]
    #[bench::alternating(args = (10usize), setup = setup_native_eae8e58c1766f496)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eae8e58c1766f496)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eae8e58c1766f496)]
    fn native_eae8e58c1766f496(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eae8e58c1766f496"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eae8e58c1766f496(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EAE8E58C1766F496,
        GROUP_NAME,
        "count_rust_streamjob_d_jar_eae8e58c1766f496"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eae8e58c1766f496)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eae8e58c1766f496)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eae8e58c1766f496)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eae8e58c1766f496)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eae8e58c1766f496)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eae8e58c1766f496)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eae8e58c1766f496)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eae8e58c1766f496)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eae8e58c1766f496)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eae8e58c1766f496)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eae8e58c1766f496)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eae8e58c1766f496)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eae8e58c1766f496)]
    fn rust_eae8e58c1766f496(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eae8e58c1766f496"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eae8e58c1766f496(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EAE8E58C1766F496,
        GROUP_NAME,
        "count_rust_streamjob_d_jar_eae8e58c1766f496"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eae8e58c1766f496)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eae8e58c1766f496)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eae8e58c1766f496)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eae8e58c1766f496)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eae8e58c1766f496)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eae8e58c1766f496)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eae8e58c1766f496)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eae8e58c1766f496)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eae8e58c1766f496)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eae8e58c1766f496)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eae8e58c1766f496)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eae8e58c1766f496)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eae8e58c1766f496)]
    fn reference_eae8e58c1766f496(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eae8e58c1766f496"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f6f5b1e35050c343(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F6F5B1E35050C343, GROUP_NAME, "count_java_d_f6f5b1e35050c343")]
    #[bench::empty(args = (0usize), setup = setup_native_f6f5b1e35050c343)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f6f5b1e35050c343)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f6f5b1e35050c343)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f6f5b1e35050c343)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f6f5b1e35050c343)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f6f5b1e35050c343)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f6f5b1e35050c343)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f6f5b1e35050c343)]
    #[bench::space_run(args = (8usize), setup = setup_native_f6f5b1e35050c343)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f6f5b1e35050c343)]
    #[bench::alternating(args = (10usize), setup = setup_native_f6f5b1e35050c343)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f6f5b1e35050c343)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f6f5b1e35050c343)]
    fn native_f6f5b1e35050c343(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f6f5b1e35050c343"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6f5b1e35050c343(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F6F5B1E35050C343, GROUP_NAME, "count_rust_d_f6f5b1e35050c343")]
    #[bench::empty(args = (0usize), setup = setup_rust_f6f5b1e35050c343)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6f5b1e35050c343)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6f5b1e35050c343)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6f5b1e35050c343)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6f5b1e35050c343)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6f5b1e35050c343)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6f5b1e35050c343)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6f5b1e35050c343)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6f5b1e35050c343)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6f5b1e35050c343)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6f5b1e35050c343)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6f5b1e35050c343)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6f5b1e35050c343)]
    fn rust_f6f5b1e35050c343(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6f5b1e35050c343"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6f5b1e35050c343(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6F5B1E35050C343,
        GROUP_NAME,
        "count_rust_d_f6f5b1e35050c343"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6f5b1e35050c343)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6f5b1e35050c343)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6f5b1e35050c343)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6f5b1e35050c343)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6f5b1e35050c343)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6f5b1e35050c343)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6f5b1e35050c343)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6f5b1e35050c343)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6f5b1e35050c343)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6f5b1e35050c343)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6f5b1e35050c343)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6f5b1e35050c343)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6f5b1e35050c343)]
    fn reference_f6f5b1e35050c343(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6f5b1e35050c343"
        );
        std::hint::black_box(result)
    }
    fn setup_native_41981ebbffa3635a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_41981EBBFFA3635A,
        GROUP_NAME,
        "count_java_p_alpha_41981ebbffa3635a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_41981ebbffa3635a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_41981ebbffa3635a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_41981ebbffa3635a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_41981ebbffa3635a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_41981ebbffa3635a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_41981ebbffa3635a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_41981ebbffa3635a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_41981ebbffa3635a)]
    #[bench::space_run(args = (8usize), setup = setup_native_41981ebbffa3635a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_41981ebbffa3635a)]
    #[bench::alternating(args = (10usize), setup = setup_native_41981ebbffa3635a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_41981ebbffa3635a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_41981ebbffa3635a)]
    fn native_41981ebbffa3635a(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_41981ebbffa3635a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41981ebbffa3635a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41981EBBFFA3635A,
        GROUP_NAME,
        "count_rust_p_alpha_41981ebbffa3635a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41981ebbffa3635a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41981ebbffa3635a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41981ebbffa3635a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41981ebbffa3635a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41981ebbffa3635a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41981ebbffa3635a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41981ebbffa3635a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41981ebbffa3635a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41981ebbffa3635a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41981ebbffa3635a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41981ebbffa3635a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41981ebbffa3635a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41981ebbffa3635a)]
    fn rust_41981ebbffa3635a(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41981ebbffa3635a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41981ebbffa3635a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41981EBBFFA3635A,
        GROUP_NAME,
        "count_rust_p_alpha_41981ebbffa3635a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41981ebbffa3635a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41981ebbffa3635a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41981ebbffa3635a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41981ebbffa3635a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41981ebbffa3635a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41981ebbffa3635a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41981ebbffa3635a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41981ebbffa3635a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41981ebbffa3635a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41981ebbffa3635a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41981ebbffa3635a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41981ebbffa3635a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41981ebbffa3635a)]
    fn reference_41981ebbffa3635a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41981ebbffa3635a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8387e3c01487f44a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8387E3C01487F44A,
        GROUP_NAME,
        "count_java_p_alpha_8387e3c01487f44a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8387e3c01487f44a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8387e3c01487f44a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8387e3c01487f44a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8387e3c01487f44a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8387e3c01487f44a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8387e3c01487f44a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8387e3c01487f44a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8387e3c01487f44a)]
    #[bench::space_run(args = (8usize), setup = setup_native_8387e3c01487f44a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8387e3c01487f44a)]
    #[bench::alternating(args = (10usize), setup = setup_native_8387e3c01487f44a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8387e3c01487f44a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8387e3c01487f44a)]
    fn native_8387e3c01487f44a(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8387e3c01487f44a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8387e3c01487f44a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8387E3C01487F44A,
        GROUP_NAME,
        "count_rust_p_alpha_8387e3c01487f44a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8387e3c01487f44a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8387e3c01487f44a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8387e3c01487f44a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8387e3c01487f44a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8387e3c01487f44a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8387e3c01487f44a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8387e3c01487f44a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8387e3c01487f44a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8387e3c01487f44a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8387e3c01487f44a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8387e3c01487f44a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8387e3c01487f44a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8387e3c01487f44a)]
    fn rust_8387e3c01487f44a(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8387e3c01487f44a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8387e3c01487f44a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8387E3C01487F44A,
        GROUP_NAME,
        "count_rust_p_alpha_8387e3c01487f44a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8387e3c01487f44a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8387e3c01487f44a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8387e3c01487f44a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8387e3c01487f44a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8387e3c01487f44a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8387e3c01487f44a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8387e3c01487f44a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8387e3c01487f44a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8387e3c01487f44a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8387e3c01487f44a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8387e3c01487f44a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8387e3c01487f44a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8387e3c01487f44a)]
    fn reference_8387e3c01487f44a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8387e3c01487f44a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_91d6c60c9c7fdeca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_91D6C60C9C7FDECA,
        GROUP_NAME,
        "count_java_pattern_91d6c60c9c7fdeca"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_91d6c60c9c7fdeca)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_91d6c60c9c7fdeca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_91d6c60c9c7fdeca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_91d6c60c9c7fdeca)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_91d6c60c9c7fdeca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_91d6c60c9c7fdeca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_91d6c60c9c7fdeca)]
    #[bench::zero_run(args = (7usize), setup = setup_native_91d6c60c9c7fdeca)]
    #[bench::space_run(args = (8usize), setup = setup_native_91d6c60c9c7fdeca)]
    #[bench::newline_run(args = (9usize), setup = setup_native_91d6c60c9c7fdeca)]
    #[bench::alternating(args = (10usize), setup = setup_native_91d6c60c9c7fdeca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_91d6c60c9c7fdeca)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_91d6c60c9c7fdeca)]
    fn native_91d6c60c9c7fdeca(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_91d6c60c9c7fdeca"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_91d6c60c9c7fdeca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_91D6C60C9C7FDECA,
        GROUP_NAME,
        "count_rust_pattern_91d6c60c9c7fdeca"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_91d6c60c9c7fdeca)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_91d6c60c9c7fdeca)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_91d6c60c9c7fdeca)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_91d6c60c9c7fdeca)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_91d6c60c9c7fdeca)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_91d6c60c9c7fdeca)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_91d6c60c9c7fdeca)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_91d6c60c9c7fdeca)]
    #[bench::space_run(args = (8usize), setup = setup_rust_91d6c60c9c7fdeca)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_91d6c60c9c7fdeca)]
    #[bench::alternating(args = (10usize), setup = setup_rust_91d6c60c9c7fdeca)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_91d6c60c9c7fdeca)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_91d6c60c9c7fdeca)]
    fn rust_91d6c60c9c7fdeca(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_91d6c60c9c7fdeca"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_91d6c60c9c7fdeca(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_91D6C60C9C7FDECA,
        GROUP_NAME,
        "count_rust_pattern_91d6c60c9c7fdeca"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_91d6c60c9c7fdeca)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_91d6c60c9c7fdeca)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_91d6c60c9c7fdeca)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_91d6c60c9c7fdeca)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_91d6c60c9c7fdeca)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_91d6c60c9c7fdeca)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_91d6c60c9c7fdeca)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_91d6c60c9c7fdeca)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_91d6c60c9c7fdeca)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_91d6c60c9c7fdeca)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_91d6c60c9c7fdeca)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_91d6c60c9c7fdeca)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_91d6c60c9c7fdeca)]
    fn reference_91d6c60c9c7fdeca(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_91d6c60c9c7fdeca"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cadd0e6a475ac4c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_CADD0E6A475AC4C9, GROUP_NAME, "count_java_w_cadd0e6a475ac4c9")]
    #[bench::empty(args = (0usize), setup = setup_native_cadd0e6a475ac4c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cadd0e6a475ac4c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cadd0e6a475ac4c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cadd0e6a475ac4c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cadd0e6a475ac4c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cadd0e6a475ac4c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cadd0e6a475ac4c9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cadd0e6a475ac4c9)]
    #[bench::space_run(args = (8usize), setup = setup_native_cadd0e6a475ac4c9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cadd0e6a475ac4c9)]
    #[bench::alternating(args = (10usize), setup = setup_native_cadd0e6a475ac4c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cadd0e6a475ac4c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cadd0e6a475ac4c9)]
    fn native_cadd0e6a475ac4c9(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cadd0e6a475ac4c9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cadd0e6a475ac4c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CADD0E6A475AC4C9, GROUP_NAME, "count_rust_w_cadd0e6a475ac4c9")]
    #[bench::empty(args = (0usize), setup = setup_rust_cadd0e6a475ac4c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cadd0e6a475ac4c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cadd0e6a475ac4c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cadd0e6a475ac4c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cadd0e6a475ac4c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cadd0e6a475ac4c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cadd0e6a475ac4c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cadd0e6a475ac4c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cadd0e6a475ac4c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cadd0e6a475ac4c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cadd0e6a475ac4c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cadd0e6a475ac4c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cadd0e6a475ac4c9)]
    fn rust_cadd0e6a475ac4c9(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cadd0e6a475ac4c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cadd0e6a475ac4c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CADD0E6A475AC4C9,
        GROUP_NAME,
        "count_rust_w_cadd0e6a475ac4c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cadd0e6a475ac4c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cadd0e6a475ac4c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cadd0e6a475ac4c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cadd0e6a475ac4c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cadd0e6a475ac4c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cadd0e6a475ac4c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cadd0e6a475ac4c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cadd0e6a475ac4c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cadd0e6a475ac4c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cadd0e6a475ac4c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cadd0e6a475ac4c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cadd0e6a475ac4c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cadd0e6a475ac4c9)]
    fn reference_cadd0e6a475ac4c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cadd0e6a475ac4c9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d8528863a9bb31ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D8528863A9BB31AE,
        GROUP_NAME,
        "count_java_file_jar_d8528863a9bb31ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d8528863a9bb31ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d8528863a9bb31ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d8528863a9bb31ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d8528863a9bb31ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d8528863a9bb31ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d8528863a9bb31ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d8528863a9bb31ae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d8528863a9bb31ae)]
    #[bench::space_run(args = (8usize), setup = setup_native_d8528863a9bb31ae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d8528863a9bb31ae)]
    #[bench::alternating(args = (10usize), setup = setup_native_d8528863a9bb31ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d8528863a9bb31ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d8528863a9bb31ae)]
    fn native_d8528863a9bb31ae(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d8528863a9bb31ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8528863a9bb31ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D8528863A9BB31AE,
        GROUP_NAME,
        "count_rust_file_jar_d8528863a9bb31ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d8528863a9bb31ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8528863a9bb31ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8528863a9bb31ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8528863a9bb31ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8528863a9bb31ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8528863a9bb31ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8528863a9bb31ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8528863a9bb31ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8528863a9bb31ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8528863a9bb31ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8528863a9bb31ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8528863a9bb31ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8528863a9bb31ae)]
    fn rust_d8528863a9bb31ae(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8528863a9bb31ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8528863a9bb31ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8528863A9BB31AE,
        GROUP_NAME,
        "count_rust_file_jar_d8528863a9bb31ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8528863a9bb31ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8528863a9bb31ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8528863a9bb31ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8528863a9bb31ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8528863a9bb31ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8528863a9bb31ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8528863a9bb31ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8528863a9bb31ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8528863a9bb31ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8528863a9bb31ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8528863a9bb31ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8528863a9bb31ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8528863a9bb31ae)]
    fn reference_d8528863a9bb31ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8528863a9bb31ae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5c75c23bba60a816(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5C75C23BBA60A816,
        GROUP_NAME,
        "count_java_java_lang_object_wait_5c75c23bba60a816"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5c75c23bba60a816)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5c75c23bba60a816)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5c75c23bba60a816)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5c75c23bba60a816)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5c75c23bba60a816)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5c75c23bba60a816)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5c75c23bba60a816)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5c75c23bba60a816)]
    #[bench::space_run(args = (8usize), setup = setup_native_5c75c23bba60a816)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5c75c23bba60a816)]
    #[bench::alternating(args = (10usize), setup = setup_native_5c75c23bba60a816)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5c75c23bba60a816)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5c75c23bba60a816)]
    fn native_5c75c23bba60a816(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5c75c23bba60a816"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5c75c23bba60a816(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5C75C23BBA60A816,
        GROUP_NAME,
        "count_rust_java_lang_object_wait_5c75c23bba60a816"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5c75c23bba60a816)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5c75c23bba60a816)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5c75c23bba60a816)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5c75c23bba60a816)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5c75c23bba60a816)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5c75c23bba60a816)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5c75c23bba60a816)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5c75c23bba60a816)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5c75c23bba60a816)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5c75c23bba60a816)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5c75c23bba60a816)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5c75c23bba60a816)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5c75c23bba60a816)]
    fn rust_5c75c23bba60a816(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5c75c23bba60a816"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5c75c23bba60a816(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5C75C23BBA60A816,
        GROUP_NAME,
        "count_rust_java_lang_object_wait_5c75c23bba60a816"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5c75c23bba60a816)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5c75c23bba60a816)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5c75c23bba60a816)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5c75c23bba60a816)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5c75c23bba60a816)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5c75c23bba60a816)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5c75c23bba60a816)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5c75c23bba60a816)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5c75c23bba60a816)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5c75c23bba60a816)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5c75c23bba60a816)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5c75c23bba60a816)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5c75c23bba60a816)]
    fn reference_5c75c23bba60a816(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5c75c23bba60a816"
        );
        std::hint::black_box(result)
    }
    fn setup_native_db6dfc9c27dc425b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DB6DFC9C27DC425B,
        GROUP_NAME,
        "count_java_java_lang_object_wait_db6dfc9c27dc425b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_db6dfc9c27dc425b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_db6dfc9c27dc425b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_db6dfc9c27dc425b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_db6dfc9c27dc425b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_db6dfc9c27dc425b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_db6dfc9c27dc425b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_db6dfc9c27dc425b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_db6dfc9c27dc425b)]
    #[bench::space_run(args = (8usize), setup = setup_native_db6dfc9c27dc425b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_db6dfc9c27dc425b)]
    #[bench::alternating(args = (10usize), setup = setup_native_db6dfc9c27dc425b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_db6dfc9c27dc425b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_db6dfc9c27dc425b)]
    fn native_db6dfc9c27dc425b(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_db6dfc9c27dc425b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db6dfc9c27dc425b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DB6DFC9C27DC425B,
        GROUP_NAME,
        "count_rust_java_lang_object_wait_db6dfc9c27dc425b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_db6dfc9c27dc425b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db6dfc9c27dc425b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db6dfc9c27dc425b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db6dfc9c27dc425b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db6dfc9c27dc425b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db6dfc9c27dc425b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db6dfc9c27dc425b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db6dfc9c27dc425b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db6dfc9c27dc425b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db6dfc9c27dc425b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db6dfc9c27dc425b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db6dfc9c27dc425b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db6dfc9c27dc425b)]
    fn rust_db6dfc9c27dc425b(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db6dfc9c27dc425b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db6dfc9c27dc425b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB6DFC9C27DC425B,
        GROUP_NAME,
        "count_rust_java_lang_object_wait_db6dfc9c27dc425b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db6dfc9c27dc425b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db6dfc9c27dc425b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db6dfc9c27dc425b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db6dfc9c27dc425b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db6dfc9c27dc425b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db6dfc9c27dc425b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db6dfc9c27dc425b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db6dfc9c27dc425b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db6dfc9c27dc425b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db6dfc9c27dc425b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db6dfc9c27dc425b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db6dfc9c27dc425b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db6dfc9c27dc425b)]
    fn reference_db6dfc9c27dc425b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db6dfc9c27dc425b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6f12f67e7c30b9d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6F12F67E7C30B9D7,
        GROUP_NAME,
        "count_java_info_plugin_6f12f67e7c30b9d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6f12f67e7c30b9d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6f12f67e7c30b9d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6f12f67e7c30b9d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6f12f67e7c30b9d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6f12f67e7c30b9d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6f12f67e7c30b9d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6f12f67e7c30b9d7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6f12f67e7c30b9d7)]
    #[bench::space_run(args = (8usize), setup = setup_native_6f12f67e7c30b9d7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6f12f67e7c30b9d7)]
    #[bench::alternating(args = (10usize), setup = setup_native_6f12f67e7c30b9d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6f12f67e7c30b9d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6f12f67e7c30b9d7)]
    fn native_6f12f67e7c30b9d7(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6f12f67e7c30b9d7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f12f67e7c30b9d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6F12F67E7C30B9D7,
        GROUP_NAME,
        "count_rust_info_plugin_6f12f67e7c30b9d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6f12f67e7c30b9d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f12f67e7c30b9d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f12f67e7c30b9d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f12f67e7c30b9d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f12f67e7c30b9d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f12f67e7c30b9d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f12f67e7c30b9d7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f12f67e7c30b9d7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f12f67e7c30b9d7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f12f67e7c30b9d7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f12f67e7c30b9d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f12f67e7c30b9d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f12f67e7c30b9d7)]
    fn rust_6f12f67e7c30b9d7(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f12f67e7c30b9d7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f12f67e7c30b9d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F12F67E7C30B9D7,
        GROUP_NAME,
        "count_rust_info_plugin_6f12f67e7c30b9d7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f12f67e7c30b9d7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f12f67e7c30b9d7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f12f67e7c30b9d7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f12f67e7c30b9d7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f12f67e7c30b9d7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f12f67e7c30b9d7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f12f67e7c30b9d7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f12f67e7c30b9d7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f12f67e7c30b9d7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f12f67e7c30b9d7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f12f67e7c30b9d7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f12f67e7c30b9d7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f12f67e7c30b9d7)]
    fn reference_6f12f67e7c30b9d7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f12f67e7c30b9d7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dab4fe995da0c519(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DAB4FE995DA0C519,
        GROUP_NAME,
        "count_java_u_a_fa_f_dab4fe995da0c519"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dab4fe995da0c519)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dab4fe995da0c519)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dab4fe995da0c519)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dab4fe995da0c519)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dab4fe995da0c519)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dab4fe995da0c519)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dab4fe995da0c519)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dab4fe995da0c519)]
    #[bench::space_run(args = (8usize), setup = setup_native_dab4fe995da0c519)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dab4fe995da0c519)]
    #[bench::alternating(args = (10usize), setup = setup_native_dab4fe995da0c519)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dab4fe995da0c519)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dab4fe995da0c519)]
    fn native_dab4fe995da0c519(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dab4fe995da0c519"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dab4fe995da0c519(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DAB4FE995DA0C519,
        GROUP_NAME,
        "count_rust_u_a_fa_f_dab4fe995da0c519"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dab4fe995da0c519)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dab4fe995da0c519)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dab4fe995da0c519)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dab4fe995da0c519)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dab4fe995da0c519)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dab4fe995da0c519)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dab4fe995da0c519)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dab4fe995da0c519)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dab4fe995da0c519)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dab4fe995da0c519)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dab4fe995da0c519)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dab4fe995da0c519)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dab4fe995da0c519)]
    fn rust_dab4fe995da0c519(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dab4fe995da0c519"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dab4fe995da0c519(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DAB4FE995DA0C519,
        GROUP_NAME,
        "count_rust_u_a_fa_f_dab4fe995da0c519"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dab4fe995da0c519)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dab4fe995da0c519)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dab4fe995da0c519)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dab4fe995da0c519)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dab4fe995da0c519)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dab4fe995da0c519)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dab4fe995da0c519)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dab4fe995da0c519)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dab4fe995da0c519)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dab4fe995da0c519)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dab4fe995da0c519)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dab4fe995da0c519)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dab4fe995da0c519)]
    fn reference_dab4fe995da0c519(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dab4fe995da0c519"
        );
        std::hint::black_box(result)
    }
    fn setup_native_df3c419fb95de055(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DF3C419FB95DE055,
        GROUP_NAME,
        "count_java_parking_to_wait_for_df3c419fb95de055"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_df3c419fb95de055)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_df3c419fb95de055)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_df3c419fb95de055)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_df3c419fb95de055)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_df3c419fb95de055)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_df3c419fb95de055)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_df3c419fb95de055)]
    #[bench::zero_run(args = (7usize), setup = setup_native_df3c419fb95de055)]
    #[bench::space_run(args = (8usize), setup = setup_native_df3c419fb95de055)]
    #[bench::newline_run(args = (9usize), setup = setup_native_df3c419fb95de055)]
    #[bench::alternating(args = (10usize), setup = setup_native_df3c419fb95de055)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_df3c419fb95de055)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_df3c419fb95de055)]
    fn native_df3c419fb95de055(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_df3c419fb95de055"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_df3c419fb95de055(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DF3C419FB95DE055,
        GROUP_NAME,
        "count_rust_parking_to_wait_for_df3c419fb95de055"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_df3c419fb95de055)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_df3c419fb95de055)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_df3c419fb95de055)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_df3c419fb95de055)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_df3c419fb95de055)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_df3c419fb95de055)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_df3c419fb95de055)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_df3c419fb95de055)]
    #[bench::space_run(args = (8usize), setup = setup_rust_df3c419fb95de055)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_df3c419fb95de055)]
    #[bench::alternating(args = (10usize), setup = setup_rust_df3c419fb95de055)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_df3c419fb95de055)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_df3c419fb95de055)]
    fn rust_df3c419fb95de055(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_df3c419fb95de055"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_df3c419fb95de055(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DF3C419FB95DE055,
        GROUP_NAME,
        "count_rust_parking_to_wait_for_df3c419fb95de055"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_df3c419fb95de055)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_df3c419fb95de055)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_df3c419fb95de055)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_df3c419fb95de055)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_df3c419fb95de055)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_df3c419fb95de055)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_df3c419fb95de055)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_df3c419fb95de055)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_df3c419fb95de055)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_df3c419fb95de055)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_df3c419fb95de055)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_df3c419fb95de055)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_df3c419fb95de055)]
    fn reference_df3c419fb95de055(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_df3c419fb95de055"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a74b09db0c08aad2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A74B09DB0C08AAD2,
        GROUP_NAME,
        "count_java_a_href_a74b09db0c08aad2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a74b09db0c08aad2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a74b09db0c08aad2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a74b09db0c08aad2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a74b09db0c08aad2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a74b09db0c08aad2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a74b09db0c08aad2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a74b09db0c08aad2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a74b09db0c08aad2)]
    #[bench::space_run(args = (8usize), setup = setup_native_a74b09db0c08aad2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a74b09db0c08aad2)]
    #[bench::alternating(args = (10usize), setup = setup_native_a74b09db0c08aad2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a74b09db0c08aad2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a74b09db0c08aad2)]
    fn native_a74b09db0c08aad2(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a74b09db0c08aad2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a74b09db0c08aad2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A74B09DB0C08AAD2,
        GROUP_NAME,
        "count_rust_a_href_a74b09db0c08aad2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a74b09db0c08aad2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a74b09db0c08aad2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a74b09db0c08aad2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a74b09db0c08aad2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a74b09db0c08aad2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a74b09db0c08aad2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a74b09db0c08aad2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a74b09db0c08aad2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a74b09db0c08aad2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a74b09db0c08aad2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a74b09db0c08aad2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a74b09db0c08aad2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a74b09db0c08aad2)]
    fn rust_a74b09db0c08aad2(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a74b09db0c08aad2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a74b09db0c08aad2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A74B09DB0C08AAD2,
        GROUP_NAME,
        "count_rust_a_href_a74b09db0c08aad2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a74b09db0c08aad2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a74b09db0c08aad2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a74b09db0c08aad2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a74b09db0c08aad2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a74b09db0c08aad2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a74b09db0c08aad2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a74b09db0c08aad2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a74b09db0c08aad2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a74b09db0c08aad2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a74b09db0c08aad2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a74b09db0c08aad2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a74b09db0c08aad2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a74b09db0c08aad2)]
    fn reference_a74b09db0c08aad2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a74b09db0c08aad2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1e5cff738f64d9d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1E5CFF738F64D9D4,
        GROUP_NAME,
        "count_java_password_1e5cff738f64d9d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1e5cff738f64d9d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1e5cff738f64d9d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1e5cff738f64d9d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1e5cff738f64d9d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1e5cff738f64d9d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1e5cff738f64d9d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1e5cff738f64d9d4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1e5cff738f64d9d4)]
    #[bench::space_run(args = (8usize), setup = setup_native_1e5cff738f64d9d4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1e5cff738f64d9d4)]
    #[bench::alternating(args = (10usize), setup = setup_native_1e5cff738f64d9d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1e5cff738f64d9d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1e5cff738f64d9d4)]
    fn native_1e5cff738f64d9d4(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1e5cff738f64d9d4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1e5cff738f64d9d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1E5CFF738F64D9D4,
        GROUP_NAME,
        "count_rust_password_1e5cff738f64d9d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1e5cff738f64d9d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1e5cff738f64d9d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1e5cff738f64d9d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1e5cff738f64d9d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1e5cff738f64d9d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1e5cff738f64d9d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1e5cff738f64d9d4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1e5cff738f64d9d4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1e5cff738f64d9d4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1e5cff738f64d9d4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1e5cff738f64d9d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1e5cff738f64d9d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1e5cff738f64d9d4)]
    fn rust_1e5cff738f64d9d4(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1e5cff738f64d9d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e5cff738f64d9d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E5CFF738F64D9D4,
        GROUP_NAME,
        "count_rust_password_1e5cff738f64d9d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e5cff738f64d9d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e5cff738f64d9d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e5cff738f64d9d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e5cff738f64d9d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e5cff738f64d9d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e5cff738f64d9d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e5cff738f64d9d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e5cff738f64d9d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e5cff738f64d9d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e5cff738f64d9d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e5cff738f64d9d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e5cff738f64d9d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e5cff738f64d9d4)]
    fn reference_1e5cff738f64d9d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e5cff738f64d9d4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5e5c31b498d8c682(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5E5C31B498D8C682,
        GROUP_NAME,
        "count_java_pattern_5e5c31b498d8c682"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5e5c31b498d8c682)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e5c31b498d8c682)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e5c31b498d8c682)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e5c31b498d8c682)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e5c31b498d8c682)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e5c31b498d8c682)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e5c31b498d8c682)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e5c31b498d8c682)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e5c31b498d8c682)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e5c31b498d8c682)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e5c31b498d8c682)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e5c31b498d8c682)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e5c31b498d8c682)]
    fn native_5e5c31b498d8c682(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e5c31b498d8c682"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e5c31b498d8c682(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E5C31B498D8C682,
        GROUP_NAME,
        "count_rust_pattern_5e5c31b498d8c682"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e5c31b498d8c682)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e5c31b498d8c682)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e5c31b498d8c682)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e5c31b498d8c682)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e5c31b498d8c682)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e5c31b498d8c682)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e5c31b498d8c682)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e5c31b498d8c682)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e5c31b498d8c682)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e5c31b498d8c682)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e5c31b498d8c682)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e5c31b498d8c682)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e5c31b498d8c682)]
    fn rust_5e5c31b498d8c682(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e5c31b498d8c682"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e5c31b498d8c682(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E5C31B498D8C682,
        GROUP_NAME,
        "count_rust_pattern_5e5c31b498d8c682"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e5c31b498d8c682)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e5c31b498d8c682)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e5c31b498d8c682)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e5c31b498d8c682)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e5c31b498d8c682)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e5c31b498d8c682)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e5c31b498d8c682)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e5c31b498d8c682)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e5c31b498d8c682)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e5c31b498d8c682)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e5c31b498d8c682)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e5c31b498d8c682)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e5c31b498d8c682)]
    fn reference_5e5c31b498d8c682(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e5c31b498d8c682"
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
                criterion::BenchmarkId::new(NATIVE_9783F0CB7FCD6D1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9783f0cb7fcd6d1e(regime);
                    bencher.iter(|| native_9783f0cb7fcd6d1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9783F0CB7FCD6D1E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9783f0cb7fcd6d1e(regime);
                    bencher.iter(|| rust_9783f0cb7fcd6d1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9783F0CB7FCD6D1E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9783f0cb7fcd6d1e(regime);
                    bencher.iter(|| reference_9783f0cb7fcd6d1e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EDF915DB66732A08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_edf915db66732a08(regime);
                    bencher.iter(|| native_edf915db66732a08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EDF915DB66732A08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_edf915db66732a08(regime);
                    bencher.iter(|| rust_edf915db66732a08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EDF915DB66732A08.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_edf915db66732a08(regime);
                    bencher.iter(|| reference_edf915db66732a08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C08365316DDA8299.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c08365316dda8299(regime);
                    bencher.iter(|| native_c08365316dda8299(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C08365316DDA8299.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c08365316dda8299(regime);
                    bencher.iter(|| rust_c08365316dda8299(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C08365316DDA8299.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c08365316dda8299(regime);
                    bencher.iter(|| reference_c08365316dda8299(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8A9D8C5241C282C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8a9d8c5241c282c9(regime);
                    bencher.iter(|| native_8a9d8c5241c282c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8A9D8C5241C282C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8a9d8c5241c282c9(regime);
                    bencher.iter(|| rust_8a9d8c5241c282c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8A9D8C5241C282C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8a9d8c5241c282c9(regime);
                    bencher.iter(|| reference_8a9d8c5241c282c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A801E895A7BEB09B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a801e895a7beb09b(regime);
                    bencher.iter(|| native_a801e895a7beb09b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A801E895A7BEB09B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a801e895a7beb09b(regime);
                    bencher.iter(|| rust_a801e895a7beb09b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A801E895A7BEB09B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a801e895a7beb09b(regime);
                    bencher.iter(|| reference_a801e895a7beb09b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_29C3237EB9122D51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_29c3237eb9122d51(regime);
                    bencher.iter(|| rust_29c3237eb9122d51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_29C3237EB9122D51.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_29c3237eb9122d51(regime);
                    bencher.iter(|| reference_29c3237eb9122d51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F6EF04F2B9DA39C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f6ef04f2b9da39c9(regime);
                    bencher.iter(|| native_f6ef04f2b9da39c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6EF04F2B9DA39C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6ef04f2b9da39c9(regime);
                    bencher.iter(|| rust_f6ef04f2b9da39c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6EF04F2B9DA39C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6ef04f2b9da39c9(regime);
                    bencher.iter(|| reference_f6ef04f2b9da39c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0EE582BC39998B8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0ee582bc39998b8a(regime);
                    bencher.iter(|| native_0ee582bc39998b8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0EE582BC39998B8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0ee582bc39998b8a(regime);
                    bencher.iter(|| rust_0ee582bc39998b8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0EE582BC39998B8A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ee582bc39998b8a(regime);
                    bencher.iter(|| reference_0ee582bc39998b8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A40D61F0FB2396C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a40d61f0fb2396c(regime);
                    bencher.iter(|| native_7a40d61f0fb2396c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A40D61F0FB2396C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a40d61f0fb2396c(regime);
                    bencher.iter(|| rust_7a40d61f0fb2396c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A40D61F0FB2396C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a40d61f0fb2396c(regime);
                    bencher.iter(|| reference_7a40d61f0fb2396c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C736357750344278.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c736357750344278(regime);
                    bencher.iter(|| native_c736357750344278(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C736357750344278.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c736357750344278(regime);
                    bencher.iter(|| rust_c736357750344278(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C736357750344278.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c736357750344278(regime);
                    bencher.iter(|| reference_c736357750344278(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9421FE10B42D5400.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9421fe10b42d5400(regime);
                    bencher.iter(|| rust_9421fe10b42d5400(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9421FE10B42D5400.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9421fe10b42d5400(regime);
                    bencher.iter(|| reference_9421fe10b42d5400(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B51C32DDC382F2D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b51c32ddc382f2d8(regime);
                    bencher.iter(|| rust_b51c32ddc382f2d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B51C32DDC382F2D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b51c32ddc382f2d8(regime);
                    bencher.iter(|| reference_b51c32ddc382f2d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D296A5A56266A7EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d296a5a56266a7ea(regime);
                    bencher.iter(|| rust_d296a5a56266a7ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D296A5A56266A7EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d296a5a56266a7ea(regime);
                    bencher.iter(|| reference_d296a5a56266a7ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D21776FD1DCAC715.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d21776fd1dcac715(regime);
                    bencher.iter(|| rust_d21776fd1dcac715(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D21776FD1DCAC715.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d21776fd1dcac715(regime);
                    bencher.iter(|| reference_d21776fd1dcac715(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FBAACC0AC4A1F6A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fbaacc0ac4a1f6a1(regime);
                    bencher.iter(|| native_fbaacc0ac4a1f6a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FBAACC0AC4A1F6A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fbaacc0ac4a1f6a1(regime);
                    bencher.iter(|| rust_fbaacc0ac4a1f6a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FBAACC0AC4A1F6A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fbaacc0ac4a1f6a1(regime);
                    bencher.iter(|| reference_fbaacc0ac4a1f6a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3228F40837299957.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3228f40837299957(regime);
                    bencher.iter(|| native_3228f40837299957(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3228F40837299957.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3228f40837299957(regime);
                    bencher.iter(|| rust_3228f40837299957(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3228F40837299957.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3228f40837299957(regime);
                    bencher.iter(|| reference_3228f40837299957(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4BEA5BCE62F9C600.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4bea5bce62f9c600(regime);
                    bencher.iter(|| native_4bea5bce62f9c600(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4BEA5BCE62F9C600.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4bea5bce62f9c600(regime);
                    bencher.iter(|| rust_4bea5bce62f9c600(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4BEA5BCE62F9C600.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4bea5bce62f9c600(regime);
                    bencher.iter(|| reference_4bea5bce62f9c600(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EAE8E58C1766F496.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eae8e58c1766f496(regime);
                    bencher.iter(|| native_eae8e58c1766f496(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EAE8E58C1766F496.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eae8e58c1766f496(regime);
                    bencher.iter(|| rust_eae8e58c1766f496(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EAE8E58C1766F496.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eae8e58c1766f496(regime);
                    bencher.iter(|| reference_eae8e58c1766f496(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F6F5B1E35050C343.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f6f5b1e35050c343(regime);
                    bencher.iter(|| native_f6f5b1e35050c343(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6F5B1E35050C343.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6f5b1e35050c343(regime);
                    bencher.iter(|| rust_f6f5b1e35050c343(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6F5B1E35050C343.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6f5b1e35050c343(regime);
                    bencher.iter(|| reference_f6f5b1e35050c343(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_41981EBBFFA3635A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_41981ebbffa3635a(regime);
                    bencher.iter(|| native_41981ebbffa3635a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41981EBBFFA3635A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41981ebbffa3635a(regime);
                    bencher.iter(|| rust_41981ebbffa3635a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41981EBBFFA3635A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41981ebbffa3635a(regime);
                    bencher.iter(|| reference_41981ebbffa3635a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8387E3C01487F44A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8387e3c01487f44a(regime);
                    bencher.iter(|| native_8387e3c01487f44a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8387E3C01487F44A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8387e3c01487f44a(regime);
                    bencher.iter(|| rust_8387e3c01487f44a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8387E3C01487F44A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8387e3c01487f44a(regime);
                    bencher.iter(|| reference_8387e3c01487f44a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_91D6C60C9C7FDECA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_91d6c60c9c7fdeca(regime);
                    bencher.iter(|| native_91d6c60c9c7fdeca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_91D6C60C9C7FDECA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_91d6c60c9c7fdeca(regime);
                    bencher.iter(|| rust_91d6c60c9c7fdeca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_91D6C60C9C7FDECA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_91d6c60c9c7fdeca(regime);
                    bencher.iter(|| reference_91d6c60c9c7fdeca(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CADD0E6A475AC4C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cadd0e6a475ac4c9(regime);
                    bencher.iter(|| native_cadd0e6a475ac4c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CADD0E6A475AC4C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cadd0e6a475ac4c9(regime);
                    bencher.iter(|| rust_cadd0e6a475ac4c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CADD0E6A475AC4C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cadd0e6a475ac4c9(regime);
                    bencher.iter(|| reference_cadd0e6a475ac4c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D8528863A9BB31AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d8528863a9bb31ae(regime);
                    bencher.iter(|| native_d8528863a9bb31ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8528863A9BB31AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8528863a9bb31ae(regime);
                    bencher.iter(|| rust_d8528863a9bb31ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8528863A9BB31AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8528863a9bb31ae(regime);
                    bencher.iter(|| reference_d8528863a9bb31ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5C75C23BBA60A816.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5c75c23bba60a816(regime);
                    bencher.iter(|| native_5c75c23bba60a816(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5C75C23BBA60A816.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5c75c23bba60a816(regime);
                    bencher.iter(|| rust_5c75c23bba60a816(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5C75C23BBA60A816.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5c75c23bba60a816(regime);
                    bencher.iter(|| reference_5c75c23bba60a816(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DB6DFC9C27DC425B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_db6dfc9c27dc425b(regime);
                    bencher.iter(|| native_db6dfc9c27dc425b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB6DFC9C27DC425B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db6dfc9c27dc425b(regime);
                    bencher.iter(|| rust_db6dfc9c27dc425b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB6DFC9C27DC425B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db6dfc9c27dc425b(regime);
                    bencher.iter(|| reference_db6dfc9c27dc425b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6F12F67E7C30B9D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6f12f67e7c30b9d7(regime);
                    bencher.iter(|| native_6f12f67e7c30b9d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F12F67E7C30B9D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f12f67e7c30b9d7(regime);
                    bencher.iter(|| rust_6f12f67e7c30b9d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F12F67E7C30B9D7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f12f67e7c30b9d7(regime);
                    bencher.iter(|| reference_6f12f67e7c30b9d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DAB4FE995DA0C519.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dab4fe995da0c519(regime);
                    bencher.iter(|| native_dab4fe995da0c519(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DAB4FE995DA0C519.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dab4fe995da0c519(regime);
                    bencher.iter(|| rust_dab4fe995da0c519(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DAB4FE995DA0C519.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dab4fe995da0c519(regime);
                    bencher.iter(|| reference_dab4fe995da0c519(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DF3C419FB95DE055.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_df3c419fb95de055(regime);
                    bencher.iter(|| native_df3c419fb95de055(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DF3C419FB95DE055.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_df3c419fb95de055(regime);
                    bencher.iter(|| rust_df3c419fb95de055(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DF3C419FB95DE055.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_df3c419fb95de055(regime);
                    bencher.iter(|| reference_df3c419fb95de055(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A74B09DB0C08AAD2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a74b09db0c08aad2(regime);
                    bencher.iter(|| native_a74b09db0c08aad2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A74B09DB0C08AAD2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a74b09db0c08aad2(regime);
                    bencher.iter(|| rust_a74b09db0c08aad2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A74B09DB0C08AAD2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a74b09db0c08aad2(regime);
                    bencher.iter(|| reference_a74b09db0c08aad2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1E5CFF738F64D9D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1e5cff738f64d9d4(regime);
                    bencher.iter(|| native_1e5cff738f64d9d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1E5CFF738F64D9D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1e5cff738f64d9d4(regime);
                    bencher.iter(|| rust_1e5cff738f64d9d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E5CFF738F64D9D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e5cff738f64d9d4(regime);
                    bencher.iter(|| reference_1e5cff738f64d9d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5E5C31B498D8C682.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e5c31b498d8c682(regime);
                    bencher.iter(|| native_5e5c31b498d8c682(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E5C31B498D8C682.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e5c31b498d8c682(regime);
                    bencher.iter(|| rust_5e5c31b498d8c682(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E5C31B498D8C682.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e5c31b498d8c682(regime);
                    bencher.iter(|| reference_5e5c31b498d8c682(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_9783F0CB7FCD6D1E , RUST_9783F0CB7FCD6D1E , REFERENCE_9783F0CB7FCD6D1E , NATIVE_EDF915DB66732A08 , RUST_EDF915DB66732A08 , REFERENCE_EDF915DB66732A08 , NATIVE_C08365316DDA8299 , RUST_C08365316DDA8299 , REFERENCE_C08365316DDA8299 , NATIVE_8A9D8C5241C282C9 , RUST_8A9D8C5241C282C9 , REFERENCE_8A9D8C5241C282C9 , NATIVE_A801E895A7BEB09B , RUST_A801E895A7BEB09B , REFERENCE_A801E895A7BEB09B , RUST_29C3237EB9122D51 , REFERENCE_29C3237EB9122D51 , NATIVE_F6EF04F2B9DA39C9 , RUST_F6EF04F2B9DA39C9 , REFERENCE_F6EF04F2B9DA39C9 , NATIVE_0EE582BC39998B8A , RUST_0EE582BC39998B8A , REFERENCE_0EE582BC39998B8A , NATIVE_7A40D61F0FB2396C , RUST_7A40D61F0FB2396C , REFERENCE_7A40D61F0FB2396C , NATIVE_C736357750344278 , RUST_C736357750344278 , REFERENCE_C736357750344278 , RUST_9421FE10B42D5400 , REFERENCE_9421FE10B42D5400 , RUST_B51C32DDC382F2D8 , REFERENCE_B51C32DDC382F2D8 , RUST_D296A5A56266A7EA , REFERENCE_D296A5A56266A7EA , RUST_D21776FD1DCAC715 , REFERENCE_D21776FD1DCAC715 , NATIVE_FBAACC0AC4A1F6A1 , RUST_FBAACC0AC4A1F6A1 , REFERENCE_FBAACC0AC4A1F6A1 , NATIVE_3228F40837299957 , RUST_3228F40837299957 , REFERENCE_3228F40837299957 , NATIVE_4BEA5BCE62F9C600 , RUST_4BEA5BCE62F9C600 , REFERENCE_4BEA5BCE62F9C600 , NATIVE_EAE8E58C1766F496 , RUST_EAE8E58C1766F496 , REFERENCE_EAE8E58C1766F496 , NATIVE_F6F5B1E35050C343 , RUST_F6F5B1E35050C343 , REFERENCE_F6F5B1E35050C343 , NATIVE_41981EBBFFA3635A , RUST_41981EBBFFA3635A , REFERENCE_41981EBBFFA3635A , NATIVE_8387E3C01487F44A , RUST_8387E3C01487F44A , REFERENCE_8387E3C01487F44A , NATIVE_91D6C60C9C7FDECA , RUST_91D6C60C9C7FDECA , REFERENCE_91D6C60C9C7FDECA , NATIVE_CADD0E6A475AC4C9 , RUST_CADD0E6A475AC4C9 , REFERENCE_CADD0E6A475AC4C9 , NATIVE_D8528863A9BB31AE , RUST_D8528863A9BB31AE , REFERENCE_D8528863A9BB31AE , NATIVE_5C75C23BBA60A816 , RUST_5C75C23BBA60A816 , REFERENCE_5C75C23BBA60A816 , NATIVE_DB6DFC9C27DC425B , RUST_DB6DFC9C27DC425B , REFERENCE_DB6DFC9C27DC425B , NATIVE_6F12F67E7C30B9D7 , RUST_6F12F67E7C30B9D7 , REFERENCE_6F12F67E7C30B9D7 , NATIVE_DAB4FE995DA0C519 , RUST_DAB4FE995DA0C519 , REFERENCE_DAB4FE995DA0C519 , NATIVE_DF3C419FB95DE055 , RUST_DF3C419FB95DE055 , REFERENCE_DF3C419FB95DE055 , NATIVE_A74B09DB0C08AAD2 , RUST_A74B09DB0C08AAD2 , REFERENCE_A74B09DB0C08AAD2 , NATIVE_1E5CFF738F64D9D4 , RUST_1E5CFF738F64D9D4 , REFERENCE_1E5CFF738F64D9D4 , NATIVE_5E5C31B498D8C682 , RUST_5E5C31B498D8C682 , REFERENCE_5E5C31B498D8C682] , } , } ,);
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
