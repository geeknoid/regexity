//! Count workloads for related java expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_java_repeat_unicode_003";
regexity::regex!(Native0, ".* [+|\\\\].*", dialect = Java);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, ".* [+|\\\\].*", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\s*new\\s+mode\\s*(\\d+)\\s*", dialect = Java);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\s*new\\s+mode\\s*(\\d+)\\s*", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    ".*An HTTP line is larger than \\d+ bytes.*",
    dialect = Java
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    ".*An HTTP line is larger than \\d+ bytes.*",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(?s).*problem 1005 \\(CONSTRAINT_ATT_TYPE\\), data [0-9a-f]*, Att 23 \\(userPassword\\).*",
    dialect = Java
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(?s).*problem 1005 \\(CONSTRAINT_ATT_TYPE\\), data [0-9a-f]*, Att 23 \\(userPassword\\).*",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "\\s*\\(\\s*([0-9A-Za-z:_]*)\\s*\\*\\s*\\)\\s*([0-9a-zA-Z]*)\\s*",
    dialect = Java
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "\\s*\\(\\s*([0-9A-Za-z:_]*)\\s*\\*\\s*\\)\\s*([0-9a-zA-Z]*)\\s*",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\s*###\\s*", dialect = Java);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\s*###\\s*", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    ".*The following untracked working tree files would be overwritten by.*",
    dialect = Java
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    ".*The following untracked working tree files would be overwritten by.*",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\s*\n\\s*", dialect = Java);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\s*\n\\s*", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\s*#.*", dialect = Java);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\s*#.*", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "[\n\\s]*\n[\n\\s]*", dialect = Java);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "[\n\\s]*\n[\n\\s]*", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\W*,\\W*", dialect = Java);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\W*,\\W*", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    ".*No merge strategy handled the merge.*",
    dialect = Java
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    ".*No merge strategy handled the merge.*",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    ".*Please move or remove them before.*",
    dialect = Java
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    ".*Please move or remove them before.*",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    ".*Your local changes to the following files would be overwritten by.*",
    dialect = Java
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    ".*Your local changes to the following files would be overwritten by.*",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\s*=\\s*", dialect = Java);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\s*=\\s*", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    ".*commit your changes or stash them before.*",
    dialect = Java
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    ".*commit your changes or stash them before.*",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\s*:\\s*", dialect = Java);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\s*:\\s*", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    ".*CreateProcess.*error=([0-9]+).*",
    dialect = Java
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, ".*CreateProcess.*error=([0-9]+).*", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    ".* --- maven-dependency-plugin.* @ (.*) ---.*",
    dialect = Java
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    ".* --- maven-dependency-plugin.* @ (.*) ---.*",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\s*\n\\s*\\*", dialect = Java);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\s*\n\\s*\\*", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, ".*checkstylemeta-.*\\.xml", dialect = Java);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, ".*checkstylemeta-.*\\.xml", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    ".*Merge with strategy .* failed.*",
    dialect = Java
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, ".*Merge with strategy .* failed.*", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\s*rename to\\s(.*)", dialect = Java);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\s*rename to\\s(.*)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\s*rename from\\s(.*)", dialect = Java);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\s*rename from\\s(.*)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, ",*\\s*DEV_\\w+\\s*", dialect = Java);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, ",*\\s*DEV_\\w+\\s*", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, ",*[^,].*", dialect = Java);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, ",*[^,].*", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\[*L(.*);", dialect = Java);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\[*L(.*);", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "(\\[INFO\\] )?Running (.*)", dialect = Java);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "(\\[INFO\\] )?Running (.*)", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "/?set .*", dialect = Java);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "/?set .*", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "\\r?Enter passphrase for( key)? '?(?<keyfile>[^']*)'?:\\s?",
    dialect = Java
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "\\r?Enter passphrase for( key)? '?(?<keyfile>[^']*)'?:\\s?",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "\\r?Enter PIN for '?(?<tokenLabel>[^']*)'?:\\s?",
    dialect = Java
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "\\r?Enter PIN for '?(?<tokenLabel>[^']*)'?:\\s?",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "[^,].*", dialect = Java);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "[^,].*", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3418usize,
        id: "8d5199db8a2e0906",
        pattern: ".* [+|\\\\].*",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/tools/ci/flink-ci-tools/src/main/java/org/apache/flink/tools/ci/suffixcheck/ScalaSuffixChecker.java",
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
        index: 8282usize,
        id: "0953710165d2538b",
        pattern: "\\s*new\\s+mode\\s*(\\d+)\\s*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/vcs-impl/src/com/intellij/openapi/diff/impl/patch/GitPatchParser.java",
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
        index: 3453usize,
        id: "7e05d97f4b7d43f4",
        pattern: ".*An HTTP line is larger than \\d+ bytes.*",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/modules/transport-netty4/src/javaRestTest/java/org/elasticsearch/rest/Netty4BadRequestIT.java",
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
        index: 1717usize,
        id: "96e921bbc6c6133f",
        pattern: "(?s).*problem 1005 \\(CONSTRAINT_ATT_TYPE\\), data [0-9a-f]*, Att 23 \\(userPassword\\).*",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/federation/ldap/src/main/java/org/keycloak/storage/ldap/mappers/msadlds/MSADLDSUserAccountControlStorageMapper.java",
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
        index: 8255usize,
        id: "516ba2493791507d",
        pattern: "\\s*\\(\\s*([0-9A-Za-z:_]*)\\s*\\*\\s*\\)\\s*([0-9a-zA-Z]*)\\s*",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.hotspot.agent/share/classes/sun/jvm/hotspot/utilities/CPPExpressions.java",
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
        index: 8164usize,
        id: "292c133f73d502b6",
        pattern: "\\s*###\\s*",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/checks/imports/CustomImportOrderCheck.java",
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
        index: 3467usize,
        id: "2f83015f02916a6e",
        pattern: ".*The following untracked working tree files would be overwritten by.*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/git4idea/backend/src/commands/GitUntrackedFilesOverwrittenByOperationDetector.java",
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
        index: 8155usize,
        id: "2f964ead8bd7ee41",
        pattern: "\\s*\n\\s*",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/ha/NodeFencer.java",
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
        index: 8166usize,
        id: "5765df3bba278e5b",
        pattern: "\\s*#.*",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/java.base/unix/classes/sun/nio/fs/MimeTypesFileTypeDetector.java",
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
        index: 5279usize,
        id: "6855636c3d8a073f",
        pattern: "[\n\\s]*\n[\n\\s]*",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/modules/lang-painless/src/doc/java/org/elasticsearch/painless/JavadocExtractor.java",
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
        index: 7307usize,
        id: "8a2aa878763bb3b7",
        pattern: "\\W*,\\W*",
        engine: "Java Pattern",
        url: "https://github.com/apache/kafka/blob/74e37d733b9515823c5100ce30ad1211f25a6b3f/connect/mirror/src/main/java/org/apache/kafka/connect/mirror/MirrorUtils.java",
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
        index: 3462usize,
        id: "bdb94eb9fd699f5e",
        pattern: ".*No merge strategy handled the merge.*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/git4idea/backend/src/commands/GitLocalChangesWouldBeOverwrittenDetector.java",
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
        index: 3464usize,
        id: "c20906ab6dabcbd2",
        pattern: ".*Please move or remove them before.*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/git4idea/backend/src/commands/GitUntrackedFilesOverwrittenByOperationDetector.java",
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
        index: 3471usize,
        id: "c8742aa897f35676",
        pattern: ".*Your local changes to the following files would be overwritten by.*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/git4idea/backend/src/commands/GitLocalChangesWouldBeOverwrittenDetector.java",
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
        index: 8232usize,
        id: "d47d872ac02c1532",
        pattern: "\\s*=\\s*",
        engine: "Java Pattern",
        url: "https://github.com/apache/hadoop/blob/33237971fa49f7ba0a0f4e2790dfdd7b792e8acc/hadoop-common-project/hadoop-common/src/main/java/org/apache/hadoop/util/StringUtils.java",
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
        index: 3513usize,
        id: "d7e7bbacd49c080f",
        pattern: ".*commit your changes or stash them before.*",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/plugins/git4idea/backend/src/commands/GitLocalChangesWouldBeOverwrittenDetector.java",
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
        index: 8226usize,
        id: "f01faf3118909c51",
        pattern: "\\s*:\\s*",
        engine: "Kotlin Regex (Java Pattern)",
        url: "https://github.com/ktorio/ktor/blob/127a09a20267e49191405d2bc1e4abe3dd33d349/ktor-compiler-plugin/src/io/ktor/openapi/fir/OpenApiKDocParametersParser.kt",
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
        index: 3454usize,
        id: "947e730bcb10d503",
        pattern: ".*CreateProcess.*error=([0-9]+).*",
        engine: "Java Pattern",
        url: "https://github.com/jenkinsci/jenkins/blob/982bc91d866ed90aa135b87a2cb4ac1e68c2412e/core/src/main/java/hudson/Util.java",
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
        index: 3416usize,
        id: "b4b0c00fc6c7fdb1",
        pattern: ".* --- maven-dependency-plugin.* @ (.*) ---.*",
        engine: "Java Pattern",
        url: "https://github.com/apache/flink/blob/f84ba2d871429f776a5a6ed9a3c3580fa50fcc17/tools/ci/flink-ci-tools/src/main/java/org/apache/flink/tools/ci/suffixcheck/ScalaSuffixChecker.java",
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
        index: 8156usize,
        id: "5768487bb9f31a37",
        pattern: "\\s*\n\\s*\\*",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/modules/lang-painless/src/doc/java/org/elasticsearch/painless/JavadocExtractor.java",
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
        index: 3512usize,
        id: "a831d98ae00e6847",
        pattern: ".*checkstylemeta-.*\\.xml",
        engine: "Java Pattern",
        url: "https://github.com/checkstyle/checkstyle/blob/d749cdc9b1f79c044b70a5f2d27d36fe5f4e27fd/src/main/java/com/puppycrawl/tools/checkstyle/meta/XmlMetaReader.java",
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
        index: 3461usize,
        id: "967aee2649f393c7",
        pattern: ".*Merge with strategy .* failed.*",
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
        index: 8287usize,
        id: "2beba0a3c6f9774f",
        pattern: "\\s*rename to\\s(.*)",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/vcs-impl/src/com/intellij/openapi/diff/impl/patch/GitPatchParser.java",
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
        index: 8286usize,
        id: "701d7b0cf3fe27be",
        pattern: "\\s*rename from\\s(.*)",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/vcs-impl/src/com/intellij/openapi/diff/impl/patch/GitPatchParser.java",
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
        index: 3271usize,
        id: "dd3a44a0c90ed18f",
        pattern: ",*\\s*DEV_\\w+\\s*",
        engine: "Java Pattern",
        url: "https://github.com/elastic/elasticsearch/blob/776c4345417d5a3ce973c90ae278f8f5e090e4cf/x-pack/plugin/esql/src/main/java/org/elasticsearch/xpack/esql/parser/EsqlParser.java",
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
        index: 3270usize,
        id: "e884c428ed955041",
        pattern: ",*[^,].*",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.compiler/share/classes/com/sun/tools/javac/main/Option.java",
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
        index: 7370usize,
        id: "09c6ccc413bfa9de",
        pattern: "\\[*L(.*);",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.jdeps/share/classes/com/sun/tools/jdeprscan/scan/Scan.java",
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
        index: 2683usize,
        id: "a86d2b6cab8b8f51",
        pattern: "(\\[INFO\\] )?Running (.*)",
        engine: "Java Pattern",
        url: "https://github.com/keycloak/keycloak/blob/7ae0b919b7e59311eecea5be68d3f8d18a68e251/misc/log/LogTrimmer.java",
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
        index: 3591usize,
        id: "dd473ba5438a0087",
        pattern: "/?set .*",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.jshell/share/classes/jdk/internal/jshell/tool/JShellTool.java",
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
        index: 8129usize,
        id: "4fc07c4dda4efada",
        pattern: "\\r?Enter passphrase for( key)? '?(?<keyfile>[^']*)'?:\\s?",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/external-process-auth-helper/src/externalProcessAuthHelper/SshPrompts.java",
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
        index: 8128usize,
        id: "71bdfe5394c1538e",
        pattern: "\\r?Enter PIN for '?(?<tokenLabel>[^']*)'?:\\s?",
        engine: "Java Pattern",
        url: "https://github.com/JetBrains/intellij-community/blob/3b905b4e7b1d837cf8f50a7c9de30171cbea3bfa/platform/external-process-auth-helper/src/externalProcessAuthHelper/SshPrompts.java",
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
        index: 5865usize,
        id: "ece2d94d81d73fd3",
        pattern: "[^,].*",
        engine: "Java Pattern",
        url: "https://github.com/openjdk/jdk/blob/f40a2c3625484087cfdb41d34b360414ccf0ebd0/src/jdk.compiler/share/classes/com/sun/tools/javac/main/Option.java",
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
    fn setup_native_8d5199db8a2e0906(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8D5199DB8A2E0906,
        GROUP_NAME,
        "count_java_pattern_8d5199db8a2e0906"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8d5199db8a2e0906)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8d5199db8a2e0906)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8d5199db8a2e0906)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8d5199db8a2e0906)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8d5199db8a2e0906)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8d5199db8a2e0906)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8d5199db8a2e0906)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8d5199db8a2e0906)]
    #[bench::space_run(args = (8usize), setup = setup_native_8d5199db8a2e0906)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8d5199db8a2e0906)]
    #[bench::alternating(args = (10usize), setup = setup_native_8d5199db8a2e0906)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8d5199db8a2e0906)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8d5199db8a2e0906)]
    fn native_8d5199db8a2e0906(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8d5199db8a2e0906"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d5199db8a2e0906(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8D5199DB8A2E0906,
        GROUP_NAME,
        "count_rust_pattern_8d5199db8a2e0906"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8d5199db8a2e0906)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d5199db8a2e0906)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d5199db8a2e0906)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d5199db8a2e0906)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d5199db8a2e0906)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d5199db8a2e0906)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d5199db8a2e0906)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d5199db8a2e0906)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d5199db8a2e0906)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d5199db8a2e0906)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d5199db8a2e0906)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d5199db8a2e0906)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d5199db8a2e0906)]
    fn rust_8d5199db8a2e0906(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d5199db8a2e0906"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d5199db8a2e0906(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D5199DB8A2E0906,
        GROUP_NAME,
        "count_rust_pattern_8d5199db8a2e0906"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d5199db8a2e0906)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d5199db8a2e0906)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d5199db8a2e0906)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d5199db8a2e0906)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d5199db8a2e0906)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d5199db8a2e0906)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d5199db8a2e0906)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d5199db8a2e0906)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d5199db8a2e0906)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d5199db8a2e0906)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d5199db8a2e0906)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d5199db8a2e0906)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d5199db8a2e0906)]
    fn reference_8d5199db8a2e0906(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d5199db8a2e0906"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0953710165d2538b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0953710165D2538B,
        GROUP_NAME,
        "count_java_s_new_s_mode_0953710165d2538b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0953710165d2538b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0953710165d2538b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0953710165d2538b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0953710165d2538b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0953710165d2538b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0953710165d2538b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0953710165d2538b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0953710165d2538b)]
    #[bench::space_run(args = (8usize), setup = setup_native_0953710165d2538b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0953710165d2538b)]
    #[bench::alternating(args = (10usize), setup = setup_native_0953710165d2538b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0953710165d2538b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0953710165d2538b)]
    fn native_0953710165d2538b(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0953710165d2538b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0953710165d2538b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0953710165D2538B,
        GROUP_NAME,
        "count_rust_s_new_s_mode_0953710165d2538b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0953710165d2538b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0953710165d2538b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0953710165d2538b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0953710165d2538b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0953710165d2538b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0953710165d2538b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0953710165d2538b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0953710165d2538b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0953710165d2538b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0953710165d2538b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0953710165d2538b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0953710165d2538b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0953710165d2538b)]
    fn rust_0953710165d2538b(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0953710165d2538b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0953710165d2538b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0953710165D2538B,
        GROUP_NAME,
        "count_rust_s_new_s_mode_0953710165d2538b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0953710165d2538b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0953710165d2538b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0953710165d2538b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0953710165d2538b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0953710165d2538b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0953710165d2538b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0953710165d2538b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0953710165d2538b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0953710165d2538b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0953710165d2538b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0953710165d2538b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0953710165d2538b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0953710165d2538b)]
    fn reference_0953710165d2538b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0953710165d2538b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7e05d97f4b7d43f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7E05D97F4B7D43F4,
        GROUP_NAME,
        "count_java_an_http_line_is_7e05d97f4b7d43f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7e05d97f4b7d43f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7e05d97f4b7d43f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7e05d97f4b7d43f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7e05d97f4b7d43f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7e05d97f4b7d43f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7e05d97f4b7d43f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7e05d97f4b7d43f4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7e05d97f4b7d43f4)]
    #[bench::space_run(args = (8usize), setup = setup_native_7e05d97f4b7d43f4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7e05d97f4b7d43f4)]
    #[bench::alternating(args = (10usize), setup = setup_native_7e05d97f4b7d43f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7e05d97f4b7d43f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7e05d97f4b7d43f4)]
    fn native_7e05d97f4b7d43f4(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7e05d97f4b7d43f4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e05d97f4b7d43f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7E05D97F4B7D43F4,
        GROUP_NAME,
        "count_rust_an_http_line_is_7e05d97f4b7d43f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7e05d97f4b7d43f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e05d97f4b7d43f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e05d97f4b7d43f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e05d97f4b7d43f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e05d97f4b7d43f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e05d97f4b7d43f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e05d97f4b7d43f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e05d97f4b7d43f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e05d97f4b7d43f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e05d97f4b7d43f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e05d97f4b7d43f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e05d97f4b7d43f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e05d97f4b7d43f4)]
    fn rust_7e05d97f4b7d43f4(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e05d97f4b7d43f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e05d97f4b7d43f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E05D97F4B7D43F4,
        GROUP_NAME,
        "count_rust_an_http_line_is_7e05d97f4b7d43f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e05d97f4b7d43f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e05d97f4b7d43f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e05d97f4b7d43f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e05d97f4b7d43f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e05d97f4b7d43f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e05d97f4b7d43f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e05d97f4b7d43f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e05d97f4b7d43f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e05d97f4b7d43f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e05d97f4b7d43f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e05d97f4b7d43f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e05d97f4b7d43f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e05d97f4b7d43f4)]
    fn reference_7e05d97f4b7d43f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e05d97f4b7d43f4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_96e921bbc6c6133f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_96E921BBC6C6133F,
        GROUP_NAME,
        "count_rust_s_problem_1005_constraint_96e921bbc6c6133f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_96e921bbc6c6133f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_96e921bbc6c6133f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_96e921bbc6c6133f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_96e921bbc6c6133f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_96e921bbc6c6133f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_96e921bbc6c6133f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_96e921bbc6c6133f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_96e921bbc6c6133f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_96e921bbc6c6133f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_96e921bbc6c6133f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_96e921bbc6c6133f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_96e921bbc6c6133f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_96e921bbc6c6133f)]
    fn rust_96e921bbc6c6133f(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_96e921bbc6c6133f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_96e921bbc6c6133f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_96E921BBC6C6133F,
        GROUP_NAME,
        "count_rust_s_problem_1005_constraint_96e921bbc6c6133f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_96e921bbc6c6133f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_96e921bbc6c6133f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_96e921bbc6c6133f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_96e921bbc6c6133f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_96e921bbc6c6133f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_96e921bbc6c6133f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_96e921bbc6c6133f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_96e921bbc6c6133f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_96e921bbc6c6133f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_96e921bbc6c6133f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_96e921bbc6c6133f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_96e921bbc6c6133f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_96e921bbc6c6133f)]
    fn reference_96e921bbc6c6133f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_96e921bbc6c6133f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_516ba2493791507d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_516BA2493791507D,
        GROUP_NAME,
        "count_java_s_s_0_9a_516ba2493791507d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_516ba2493791507d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_516ba2493791507d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_516ba2493791507d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_516ba2493791507d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_516ba2493791507d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_516ba2493791507d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_516ba2493791507d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_516ba2493791507d)]
    #[bench::space_run(args = (8usize), setup = setup_native_516ba2493791507d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_516ba2493791507d)]
    #[bench::alternating(args = (10usize), setup = setup_native_516ba2493791507d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_516ba2493791507d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_516ba2493791507d)]
    fn native_516ba2493791507d(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_516ba2493791507d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_516ba2493791507d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_516BA2493791507D,
        GROUP_NAME,
        "count_rust_s_s_0_9a_516ba2493791507d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_516ba2493791507d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_516ba2493791507d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_516ba2493791507d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_516ba2493791507d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_516ba2493791507d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_516ba2493791507d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_516ba2493791507d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_516ba2493791507d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_516ba2493791507d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_516ba2493791507d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_516ba2493791507d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_516ba2493791507d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_516ba2493791507d)]
    fn rust_516ba2493791507d(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_516ba2493791507d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_516ba2493791507d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_516BA2493791507D,
        GROUP_NAME,
        "count_rust_s_s_0_9a_516ba2493791507d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_516ba2493791507d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_516ba2493791507d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_516ba2493791507d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_516ba2493791507d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_516ba2493791507d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_516ba2493791507d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_516ba2493791507d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_516ba2493791507d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_516ba2493791507d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_516ba2493791507d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_516ba2493791507d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_516ba2493791507d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_516ba2493791507d)]
    fn reference_516ba2493791507d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_516ba2493791507d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_292c133f73d502b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_292C133F73D502B6, GROUP_NAME, "count_java_s_s_292c133f73d502b6")]
    #[bench::empty(args = (0usize), setup = setup_native_292c133f73d502b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_292c133f73d502b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_292c133f73d502b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_292c133f73d502b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_292c133f73d502b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_292c133f73d502b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_292c133f73d502b6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_292c133f73d502b6)]
    #[bench::space_run(args = (8usize), setup = setup_native_292c133f73d502b6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_292c133f73d502b6)]
    #[bench::alternating(args = (10usize), setup = setup_native_292c133f73d502b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_292c133f73d502b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_292c133f73d502b6)]
    fn native_292c133f73d502b6(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_292c133f73d502b6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_292c133f73d502b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_292C133F73D502B6, GROUP_NAME, "count_rust_s_s_292c133f73d502b6")]
    #[bench::empty(args = (0usize), setup = setup_rust_292c133f73d502b6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_292c133f73d502b6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_292c133f73d502b6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_292c133f73d502b6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_292c133f73d502b6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_292c133f73d502b6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_292c133f73d502b6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_292c133f73d502b6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_292c133f73d502b6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_292c133f73d502b6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_292c133f73d502b6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_292c133f73d502b6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_292c133f73d502b6)]
    fn rust_292c133f73d502b6(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_292c133f73d502b6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_292c133f73d502b6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_292C133F73D502B6,
        GROUP_NAME,
        "count_rust_s_s_292c133f73d502b6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_292c133f73d502b6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_292c133f73d502b6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_292c133f73d502b6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_292c133f73d502b6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_292c133f73d502b6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_292c133f73d502b6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_292c133f73d502b6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_292c133f73d502b6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_292c133f73d502b6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_292c133f73d502b6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_292c133f73d502b6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_292c133f73d502b6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_292c133f73d502b6)]
    fn reference_292c133f73d502b6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_292c133f73d502b6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2f83015f02916a6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2F83015F02916A6E,
        GROUP_NAME,
        "count_java_the_following_untracked_work_2f83015f02916a6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2f83015f02916a6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2f83015f02916a6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2f83015f02916a6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2f83015f02916a6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2f83015f02916a6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2f83015f02916a6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2f83015f02916a6e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2f83015f02916a6e)]
    #[bench::space_run(args = (8usize), setup = setup_native_2f83015f02916a6e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2f83015f02916a6e)]
    #[bench::alternating(args = (10usize), setup = setup_native_2f83015f02916a6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2f83015f02916a6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2f83015f02916a6e)]
    fn native_2f83015f02916a6e(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2f83015f02916a6e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f83015f02916a6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2F83015F02916A6E,
        GROUP_NAME,
        "count_rust_the_following_untracked_work_2f83015f02916a6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2f83015f02916a6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f83015f02916a6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f83015f02916a6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f83015f02916a6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f83015f02916a6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f83015f02916a6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f83015f02916a6e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f83015f02916a6e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f83015f02916a6e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f83015f02916a6e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f83015f02916a6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f83015f02916a6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f83015f02916a6e)]
    fn rust_2f83015f02916a6e(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f83015f02916a6e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f83015f02916a6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F83015F02916A6E,
        GROUP_NAME,
        "count_rust_the_following_untracked_work_2f83015f02916a6e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f83015f02916a6e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f83015f02916a6e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f83015f02916a6e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f83015f02916a6e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f83015f02916a6e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f83015f02916a6e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f83015f02916a6e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f83015f02916a6e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f83015f02916a6e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f83015f02916a6e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f83015f02916a6e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f83015f02916a6e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f83015f02916a6e)]
    fn reference_2f83015f02916a6e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f83015f02916a6e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2f964ead8bd7ee41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_2F964EAD8BD7EE41, GROUP_NAME, "count_java_s_s_2f964ead8bd7ee41")]
    #[bench::empty(args = (0usize), setup = setup_native_2f964ead8bd7ee41)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2f964ead8bd7ee41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2f964ead8bd7ee41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2f964ead8bd7ee41)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2f964ead8bd7ee41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2f964ead8bd7ee41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2f964ead8bd7ee41)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2f964ead8bd7ee41)]
    #[bench::space_run(args = (8usize), setup = setup_native_2f964ead8bd7ee41)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2f964ead8bd7ee41)]
    #[bench::alternating(args = (10usize), setup = setup_native_2f964ead8bd7ee41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2f964ead8bd7ee41)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2f964ead8bd7ee41)]
    fn native_2f964ead8bd7ee41(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2f964ead8bd7ee41"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2f964ead8bd7ee41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2F964EAD8BD7EE41, GROUP_NAME, "count_rust_s_s_2f964ead8bd7ee41")]
    #[bench::empty(args = (0usize), setup = setup_rust_2f964ead8bd7ee41)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2f964ead8bd7ee41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2f964ead8bd7ee41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2f964ead8bd7ee41)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2f964ead8bd7ee41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2f964ead8bd7ee41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2f964ead8bd7ee41)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2f964ead8bd7ee41)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2f964ead8bd7ee41)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2f964ead8bd7ee41)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2f964ead8bd7ee41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2f964ead8bd7ee41)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2f964ead8bd7ee41)]
    fn rust_2f964ead8bd7ee41(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2f964ead8bd7ee41"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f964ead8bd7ee41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F964EAD8BD7EE41,
        GROUP_NAME,
        "count_rust_s_s_2f964ead8bd7ee41"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f964ead8bd7ee41)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f964ead8bd7ee41)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f964ead8bd7ee41)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f964ead8bd7ee41)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f964ead8bd7ee41)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f964ead8bd7ee41)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f964ead8bd7ee41)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f964ead8bd7ee41)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f964ead8bd7ee41)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f964ead8bd7ee41)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f964ead8bd7ee41)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f964ead8bd7ee41)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f964ead8bd7ee41)]
    fn reference_2f964ead8bd7ee41(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f964ead8bd7ee41"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5765df3bba278e5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_5765DF3BBA278E5B, GROUP_NAME, "count_java_s_5765df3bba278e5b")]
    #[bench::empty(args = (0usize), setup = setup_native_5765df3bba278e5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5765df3bba278e5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5765df3bba278e5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5765df3bba278e5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5765df3bba278e5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5765df3bba278e5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5765df3bba278e5b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5765df3bba278e5b)]
    #[bench::space_run(args = (8usize), setup = setup_native_5765df3bba278e5b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5765df3bba278e5b)]
    #[bench::alternating(args = (10usize), setup = setup_native_5765df3bba278e5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5765df3bba278e5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5765df3bba278e5b)]
    fn native_5765df3bba278e5b(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5765df3bba278e5b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5765df3bba278e5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5765DF3BBA278E5B, GROUP_NAME, "count_rust_s_5765df3bba278e5b")]
    #[bench::empty(args = (0usize), setup = setup_rust_5765df3bba278e5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5765df3bba278e5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5765df3bba278e5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5765df3bba278e5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5765df3bba278e5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5765df3bba278e5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5765df3bba278e5b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5765df3bba278e5b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5765df3bba278e5b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5765df3bba278e5b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5765df3bba278e5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5765df3bba278e5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5765df3bba278e5b)]
    fn rust_5765df3bba278e5b(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5765df3bba278e5b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5765df3bba278e5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5765DF3BBA278E5B,
        GROUP_NAME,
        "count_rust_s_5765df3bba278e5b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5765df3bba278e5b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5765df3bba278e5b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5765df3bba278e5b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5765df3bba278e5b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5765df3bba278e5b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5765df3bba278e5b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5765df3bba278e5b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5765df3bba278e5b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5765df3bba278e5b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5765df3bba278e5b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5765df3bba278e5b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5765df3bba278e5b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5765df3bba278e5b)]
    fn reference_5765df3bba278e5b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5765df3bba278e5b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6855636c3d8a073f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_6855636C3D8A073F, GROUP_NAME, "count_java_s_s_6855636c3d8a073f")]
    #[bench::empty(args = (0usize), setup = setup_native_6855636c3d8a073f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6855636c3d8a073f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6855636c3d8a073f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6855636c3d8a073f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6855636c3d8a073f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6855636c3d8a073f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6855636c3d8a073f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6855636c3d8a073f)]
    #[bench::space_run(args = (8usize), setup = setup_native_6855636c3d8a073f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6855636c3d8a073f)]
    #[bench::alternating(args = (10usize), setup = setup_native_6855636c3d8a073f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6855636c3d8a073f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6855636c3d8a073f)]
    fn native_6855636c3d8a073f(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6855636c3d8a073f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6855636c3d8a073f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6855636C3D8A073F, GROUP_NAME, "count_rust_s_s_6855636c3d8a073f")]
    #[bench::empty(args = (0usize), setup = setup_rust_6855636c3d8a073f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6855636c3d8a073f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6855636c3d8a073f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6855636c3d8a073f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6855636c3d8a073f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6855636c3d8a073f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6855636c3d8a073f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6855636c3d8a073f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6855636c3d8a073f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6855636c3d8a073f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6855636c3d8a073f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6855636c3d8a073f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6855636c3d8a073f)]
    fn rust_6855636c3d8a073f(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6855636c3d8a073f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6855636c3d8a073f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6855636C3D8A073F,
        GROUP_NAME,
        "count_rust_s_s_6855636c3d8a073f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6855636c3d8a073f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6855636c3d8a073f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6855636c3d8a073f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6855636c3d8a073f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6855636c3d8a073f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6855636c3d8a073f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6855636c3d8a073f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6855636c3d8a073f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6855636c3d8a073f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6855636c3d8a073f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6855636c3d8a073f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6855636c3d8a073f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6855636c3d8a073f)]
    fn reference_6855636c3d8a073f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6855636c3d8a073f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8a2aa878763bb3b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_8A2AA878763BB3B7, GROUP_NAME, "count_java_w_w_8a2aa878763bb3b7")]
    #[bench::empty(args = (0usize), setup = setup_native_8a2aa878763bb3b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8a2aa878763bb3b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8a2aa878763bb3b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8a2aa878763bb3b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8a2aa878763bb3b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8a2aa878763bb3b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8a2aa878763bb3b7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8a2aa878763bb3b7)]
    #[bench::space_run(args = (8usize), setup = setup_native_8a2aa878763bb3b7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8a2aa878763bb3b7)]
    #[bench::alternating(args = (10usize), setup = setup_native_8a2aa878763bb3b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8a2aa878763bb3b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8a2aa878763bb3b7)]
    fn native_8a2aa878763bb3b7(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8a2aa878763bb3b7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8a2aa878763bb3b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8A2AA878763BB3B7, GROUP_NAME, "count_rust_w_w_8a2aa878763bb3b7")]
    #[bench::empty(args = (0usize), setup = setup_rust_8a2aa878763bb3b7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8a2aa878763bb3b7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8a2aa878763bb3b7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8a2aa878763bb3b7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8a2aa878763bb3b7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8a2aa878763bb3b7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8a2aa878763bb3b7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8a2aa878763bb3b7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8a2aa878763bb3b7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8a2aa878763bb3b7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8a2aa878763bb3b7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8a2aa878763bb3b7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8a2aa878763bb3b7)]
    fn rust_8a2aa878763bb3b7(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8a2aa878763bb3b7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8a2aa878763bb3b7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8A2AA878763BB3B7,
        GROUP_NAME,
        "count_rust_w_w_8a2aa878763bb3b7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8a2aa878763bb3b7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8a2aa878763bb3b7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8a2aa878763bb3b7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8a2aa878763bb3b7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8a2aa878763bb3b7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8a2aa878763bb3b7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8a2aa878763bb3b7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8a2aa878763bb3b7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8a2aa878763bb3b7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8a2aa878763bb3b7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8a2aa878763bb3b7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8a2aa878763bb3b7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8a2aa878763bb3b7)]
    fn reference_8a2aa878763bb3b7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8a2aa878763bb3b7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bdb94eb9fd699f5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BDB94EB9FD699F5E,
        GROUP_NAME,
        "count_java_no_merge_strategy_handled_bdb94eb9fd699f5e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bdb94eb9fd699f5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bdb94eb9fd699f5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bdb94eb9fd699f5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bdb94eb9fd699f5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bdb94eb9fd699f5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bdb94eb9fd699f5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bdb94eb9fd699f5e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bdb94eb9fd699f5e)]
    #[bench::space_run(args = (8usize), setup = setup_native_bdb94eb9fd699f5e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bdb94eb9fd699f5e)]
    #[bench::alternating(args = (10usize), setup = setup_native_bdb94eb9fd699f5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bdb94eb9fd699f5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bdb94eb9fd699f5e)]
    fn native_bdb94eb9fd699f5e(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bdb94eb9fd699f5e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bdb94eb9fd699f5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BDB94EB9FD699F5E,
        GROUP_NAME,
        "count_rust_no_merge_strategy_handled_bdb94eb9fd699f5e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bdb94eb9fd699f5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bdb94eb9fd699f5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bdb94eb9fd699f5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bdb94eb9fd699f5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bdb94eb9fd699f5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bdb94eb9fd699f5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bdb94eb9fd699f5e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bdb94eb9fd699f5e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bdb94eb9fd699f5e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bdb94eb9fd699f5e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bdb94eb9fd699f5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bdb94eb9fd699f5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bdb94eb9fd699f5e)]
    fn rust_bdb94eb9fd699f5e(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bdb94eb9fd699f5e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bdb94eb9fd699f5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BDB94EB9FD699F5E,
        GROUP_NAME,
        "count_rust_no_merge_strategy_handled_bdb94eb9fd699f5e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bdb94eb9fd699f5e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bdb94eb9fd699f5e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bdb94eb9fd699f5e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bdb94eb9fd699f5e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bdb94eb9fd699f5e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bdb94eb9fd699f5e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bdb94eb9fd699f5e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bdb94eb9fd699f5e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bdb94eb9fd699f5e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bdb94eb9fd699f5e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bdb94eb9fd699f5e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bdb94eb9fd699f5e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bdb94eb9fd699f5e)]
    fn reference_bdb94eb9fd699f5e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bdb94eb9fd699f5e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c20906ab6dabcbd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C20906AB6DABCBD2,
        GROUP_NAME,
        "count_java_please_move_or_remove_c20906ab6dabcbd2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c20906ab6dabcbd2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c20906ab6dabcbd2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c20906ab6dabcbd2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c20906ab6dabcbd2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c20906ab6dabcbd2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c20906ab6dabcbd2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c20906ab6dabcbd2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c20906ab6dabcbd2)]
    #[bench::space_run(args = (8usize), setup = setup_native_c20906ab6dabcbd2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c20906ab6dabcbd2)]
    #[bench::alternating(args = (10usize), setup = setup_native_c20906ab6dabcbd2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c20906ab6dabcbd2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c20906ab6dabcbd2)]
    fn native_c20906ab6dabcbd2(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c20906ab6dabcbd2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c20906ab6dabcbd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C20906AB6DABCBD2,
        GROUP_NAME,
        "count_rust_please_move_or_remove_c20906ab6dabcbd2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c20906ab6dabcbd2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c20906ab6dabcbd2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c20906ab6dabcbd2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c20906ab6dabcbd2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c20906ab6dabcbd2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c20906ab6dabcbd2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c20906ab6dabcbd2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c20906ab6dabcbd2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c20906ab6dabcbd2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c20906ab6dabcbd2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c20906ab6dabcbd2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c20906ab6dabcbd2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c20906ab6dabcbd2)]
    fn rust_c20906ab6dabcbd2(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c20906ab6dabcbd2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c20906ab6dabcbd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C20906AB6DABCBD2,
        GROUP_NAME,
        "count_rust_please_move_or_remove_c20906ab6dabcbd2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c20906ab6dabcbd2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c20906ab6dabcbd2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c20906ab6dabcbd2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c20906ab6dabcbd2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c20906ab6dabcbd2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c20906ab6dabcbd2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c20906ab6dabcbd2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c20906ab6dabcbd2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c20906ab6dabcbd2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c20906ab6dabcbd2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c20906ab6dabcbd2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c20906ab6dabcbd2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c20906ab6dabcbd2)]
    fn reference_c20906ab6dabcbd2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c20906ab6dabcbd2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c8742aa897f35676(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C8742AA897F35676,
        GROUP_NAME,
        "count_java_your_local_changes_to_c8742aa897f35676"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c8742aa897f35676)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c8742aa897f35676)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c8742aa897f35676)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c8742aa897f35676)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c8742aa897f35676)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c8742aa897f35676)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c8742aa897f35676)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c8742aa897f35676)]
    #[bench::space_run(args = (8usize), setup = setup_native_c8742aa897f35676)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c8742aa897f35676)]
    #[bench::alternating(args = (10usize), setup = setup_native_c8742aa897f35676)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c8742aa897f35676)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c8742aa897f35676)]
    fn native_c8742aa897f35676(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c8742aa897f35676"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c8742aa897f35676(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C8742AA897F35676,
        GROUP_NAME,
        "count_rust_your_local_changes_to_c8742aa897f35676"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c8742aa897f35676)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c8742aa897f35676)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c8742aa897f35676)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c8742aa897f35676)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c8742aa897f35676)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c8742aa897f35676)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c8742aa897f35676)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c8742aa897f35676)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c8742aa897f35676)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c8742aa897f35676)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c8742aa897f35676)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c8742aa897f35676)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c8742aa897f35676)]
    fn rust_c8742aa897f35676(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c8742aa897f35676"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8742aa897f35676(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8742AA897F35676,
        GROUP_NAME,
        "count_rust_your_local_changes_to_c8742aa897f35676"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8742aa897f35676)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8742aa897f35676)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8742aa897f35676)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8742aa897f35676)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8742aa897f35676)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8742aa897f35676)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8742aa897f35676)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8742aa897f35676)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8742aa897f35676)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8742aa897f35676)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8742aa897f35676)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8742aa897f35676)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8742aa897f35676)]
    fn reference_c8742aa897f35676(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8742aa897f35676"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d47d872ac02c1532(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_D47D872AC02C1532, GROUP_NAME, "count_java_s_s_d47d872ac02c1532")]
    #[bench::empty(args = (0usize), setup = setup_native_d47d872ac02c1532)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d47d872ac02c1532)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d47d872ac02c1532)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d47d872ac02c1532)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d47d872ac02c1532)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d47d872ac02c1532)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d47d872ac02c1532)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d47d872ac02c1532)]
    #[bench::space_run(args = (8usize), setup = setup_native_d47d872ac02c1532)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d47d872ac02c1532)]
    #[bench::alternating(args = (10usize), setup = setup_native_d47d872ac02c1532)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d47d872ac02c1532)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d47d872ac02c1532)]
    fn native_d47d872ac02c1532(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d47d872ac02c1532"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d47d872ac02c1532(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D47D872AC02C1532, GROUP_NAME, "count_rust_s_s_d47d872ac02c1532")]
    #[bench::empty(args = (0usize), setup = setup_rust_d47d872ac02c1532)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d47d872ac02c1532)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d47d872ac02c1532)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d47d872ac02c1532)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d47d872ac02c1532)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d47d872ac02c1532)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d47d872ac02c1532)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d47d872ac02c1532)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d47d872ac02c1532)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d47d872ac02c1532)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d47d872ac02c1532)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d47d872ac02c1532)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d47d872ac02c1532)]
    fn rust_d47d872ac02c1532(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d47d872ac02c1532"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d47d872ac02c1532(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D47D872AC02C1532,
        GROUP_NAME,
        "count_rust_s_s_d47d872ac02c1532"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d47d872ac02c1532)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d47d872ac02c1532)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d47d872ac02c1532)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d47d872ac02c1532)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d47d872ac02c1532)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d47d872ac02c1532)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d47d872ac02c1532)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d47d872ac02c1532)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d47d872ac02c1532)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d47d872ac02c1532)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d47d872ac02c1532)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d47d872ac02c1532)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d47d872ac02c1532)]
    fn reference_d47d872ac02c1532(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d47d872ac02c1532"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d7e7bbacd49c080f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D7E7BBACD49C080F,
        GROUP_NAME,
        "count_java_commit_your_changes_or_d7e7bbacd49c080f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d7e7bbacd49c080f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d7e7bbacd49c080f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d7e7bbacd49c080f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d7e7bbacd49c080f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d7e7bbacd49c080f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d7e7bbacd49c080f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d7e7bbacd49c080f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d7e7bbacd49c080f)]
    #[bench::space_run(args = (8usize), setup = setup_native_d7e7bbacd49c080f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d7e7bbacd49c080f)]
    #[bench::alternating(args = (10usize), setup = setup_native_d7e7bbacd49c080f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d7e7bbacd49c080f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d7e7bbacd49c080f)]
    fn native_d7e7bbacd49c080f(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d7e7bbacd49c080f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d7e7bbacd49c080f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D7E7BBACD49C080F,
        GROUP_NAME,
        "count_rust_commit_your_changes_or_d7e7bbacd49c080f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d7e7bbacd49c080f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d7e7bbacd49c080f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d7e7bbacd49c080f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d7e7bbacd49c080f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d7e7bbacd49c080f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d7e7bbacd49c080f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d7e7bbacd49c080f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d7e7bbacd49c080f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d7e7bbacd49c080f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d7e7bbacd49c080f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d7e7bbacd49c080f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d7e7bbacd49c080f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d7e7bbacd49c080f)]
    fn rust_d7e7bbacd49c080f(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d7e7bbacd49c080f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d7e7bbacd49c080f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D7E7BBACD49C080F,
        GROUP_NAME,
        "count_rust_commit_your_changes_or_d7e7bbacd49c080f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d7e7bbacd49c080f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d7e7bbacd49c080f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d7e7bbacd49c080f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d7e7bbacd49c080f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d7e7bbacd49c080f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d7e7bbacd49c080f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d7e7bbacd49c080f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d7e7bbacd49c080f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d7e7bbacd49c080f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d7e7bbacd49c080f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d7e7bbacd49c080f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d7e7bbacd49c080f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d7e7bbacd49c080f)]
    fn reference_d7e7bbacd49c080f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d7e7bbacd49c080f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f01faf3118909c51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F01FAF3118909C51, GROUP_NAME, "count_java_s_s_f01faf3118909c51")]
    #[bench::empty(args = (0usize), setup = setup_native_f01faf3118909c51)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f01faf3118909c51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f01faf3118909c51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f01faf3118909c51)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f01faf3118909c51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f01faf3118909c51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f01faf3118909c51)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f01faf3118909c51)]
    #[bench::space_run(args = (8usize), setup = setup_native_f01faf3118909c51)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f01faf3118909c51)]
    #[bench::alternating(args = (10usize), setup = setup_native_f01faf3118909c51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f01faf3118909c51)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f01faf3118909c51)]
    fn native_f01faf3118909c51(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f01faf3118909c51"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f01faf3118909c51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F01FAF3118909C51, GROUP_NAME, "count_rust_s_s_f01faf3118909c51")]
    #[bench::empty(args = (0usize), setup = setup_rust_f01faf3118909c51)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f01faf3118909c51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f01faf3118909c51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f01faf3118909c51)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f01faf3118909c51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f01faf3118909c51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f01faf3118909c51)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f01faf3118909c51)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f01faf3118909c51)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f01faf3118909c51)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f01faf3118909c51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f01faf3118909c51)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f01faf3118909c51)]
    fn rust_f01faf3118909c51(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f01faf3118909c51"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f01faf3118909c51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F01FAF3118909C51,
        GROUP_NAME,
        "count_rust_s_s_f01faf3118909c51"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f01faf3118909c51)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f01faf3118909c51)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f01faf3118909c51)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f01faf3118909c51)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f01faf3118909c51)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f01faf3118909c51)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f01faf3118909c51)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f01faf3118909c51)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f01faf3118909c51)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f01faf3118909c51)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f01faf3118909c51)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f01faf3118909c51)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f01faf3118909c51)]
    fn reference_f01faf3118909c51(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f01faf3118909c51"
        );
        std::hint::black_box(result)
    }
    fn setup_native_947e730bcb10d503(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_947E730BCB10D503,
        GROUP_NAME,
        "count_java_createprocess_error_0_9_947e730bcb10d503"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_947e730bcb10d503)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_947e730bcb10d503)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_947e730bcb10d503)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_947e730bcb10d503)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_947e730bcb10d503)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_947e730bcb10d503)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_947e730bcb10d503)]
    #[bench::zero_run(args = (7usize), setup = setup_native_947e730bcb10d503)]
    #[bench::space_run(args = (8usize), setup = setup_native_947e730bcb10d503)]
    #[bench::newline_run(args = (9usize), setup = setup_native_947e730bcb10d503)]
    #[bench::alternating(args = (10usize), setup = setup_native_947e730bcb10d503)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_947e730bcb10d503)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_947e730bcb10d503)]
    fn native_947e730bcb10d503(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_947e730bcb10d503"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_947e730bcb10d503(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_947E730BCB10D503,
        GROUP_NAME,
        "count_rust_createprocess_error_0_9_947e730bcb10d503"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_947e730bcb10d503)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_947e730bcb10d503)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_947e730bcb10d503)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_947e730bcb10d503)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_947e730bcb10d503)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_947e730bcb10d503)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_947e730bcb10d503)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_947e730bcb10d503)]
    #[bench::space_run(args = (8usize), setup = setup_rust_947e730bcb10d503)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_947e730bcb10d503)]
    #[bench::alternating(args = (10usize), setup = setup_rust_947e730bcb10d503)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_947e730bcb10d503)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_947e730bcb10d503)]
    fn rust_947e730bcb10d503(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_947e730bcb10d503"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_947e730bcb10d503(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_947E730BCB10D503,
        GROUP_NAME,
        "count_rust_createprocess_error_0_9_947e730bcb10d503"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_947e730bcb10d503)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_947e730bcb10d503)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_947e730bcb10d503)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_947e730bcb10d503)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_947e730bcb10d503)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_947e730bcb10d503)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_947e730bcb10d503)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_947e730bcb10d503)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_947e730bcb10d503)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_947e730bcb10d503)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_947e730bcb10d503)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_947e730bcb10d503)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_947e730bcb10d503)]
    fn reference_947e730bcb10d503(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_947e730bcb10d503"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b4b0c00fc6c7fdb1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B4B0C00FC6C7FDB1,
        GROUP_NAME,
        "count_java_maven_dependency_plugin_b4b0c00fc6c7fdb1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b4b0c00fc6c7fdb1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b4b0c00fc6c7fdb1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b4b0c00fc6c7fdb1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b4b0c00fc6c7fdb1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b4b0c00fc6c7fdb1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b4b0c00fc6c7fdb1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b4b0c00fc6c7fdb1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b4b0c00fc6c7fdb1)]
    #[bench::space_run(args = (8usize), setup = setup_native_b4b0c00fc6c7fdb1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b4b0c00fc6c7fdb1)]
    #[bench::alternating(args = (10usize), setup = setup_native_b4b0c00fc6c7fdb1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b4b0c00fc6c7fdb1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b4b0c00fc6c7fdb1)]
    fn native_b4b0c00fc6c7fdb1(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b4b0c00fc6c7fdb1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b4b0c00fc6c7fdb1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B4B0C00FC6C7FDB1,
        GROUP_NAME,
        "count_rust_maven_dependency_plugin_b4b0c00fc6c7fdb1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b4b0c00fc6c7fdb1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b4b0c00fc6c7fdb1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b4b0c00fc6c7fdb1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b4b0c00fc6c7fdb1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b4b0c00fc6c7fdb1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b4b0c00fc6c7fdb1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b4b0c00fc6c7fdb1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b4b0c00fc6c7fdb1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b4b0c00fc6c7fdb1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b4b0c00fc6c7fdb1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b4b0c00fc6c7fdb1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b4b0c00fc6c7fdb1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b4b0c00fc6c7fdb1)]
    fn rust_b4b0c00fc6c7fdb1(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b4b0c00fc6c7fdb1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b4b0c00fc6c7fdb1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B4B0C00FC6C7FDB1,
        GROUP_NAME,
        "count_rust_maven_dependency_plugin_b4b0c00fc6c7fdb1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b4b0c00fc6c7fdb1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b4b0c00fc6c7fdb1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b4b0c00fc6c7fdb1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b4b0c00fc6c7fdb1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b4b0c00fc6c7fdb1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b4b0c00fc6c7fdb1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b4b0c00fc6c7fdb1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b4b0c00fc6c7fdb1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b4b0c00fc6c7fdb1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b4b0c00fc6c7fdb1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b4b0c00fc6c7fdb1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b4b0c00fc6c7fdb1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b4b0c00fc6c7fdb1)]
    fn reference_b4b0c00fc6c7fdb1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b4b0c00fc6c7fdb1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5768487bb9f31a37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_5768487BB9F31A37, GROUP_NAME, "count_java_s_s_5768487bb9f31a37")]
    #[bench::empty(args = (0usize), setup = setup_native_5768487bb9f31a37)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5768487bb9f31a37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5768487bb9f31a37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5768487bb9f31a37)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5768487bb9f31a37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5768487bb9f31a37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5768487bb9f31a37)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5768487bb9f31a37)]
    #[bench::space_run(args = (8usize), setup = setup_native_5768487bb9f31a37)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5768487bb9f31a37)]
    #[bench::alternating(args = (10usize), setup = setup_native_5768487bb9f31a37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5768487bb9f31a37)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5768487bb9f31a37)]
    fn native_5768487bb9f31a37(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5768487bb9f31a37"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5768487bb9f31a37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5768487BB9F31A37, GROUP_NAME, "count_rust_s_s_5768487bb9f31a37")]
    #[bench::empty(args = (0usize), setup = setup_rust_5768487bb9f31a37)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5768487bb9f31a37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5768487bb9f31a37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5768487bb9f31a37)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5768487bb9f31a37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5768487bb9f31a37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5768487bb9f31a37)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5768487bb9f31a37)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5768487bb9f31a37)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5768487bb9f31a37)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5768487bb9f31a37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5768487bb9f31a37)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5768487bb9f31a37)]
    fn rust_5768487bb9f31a37(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5768487bb9f31a37"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5768487bb9f31a37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5768487BB9F31A37,
        GROUP_NAME,
        "count_rust_s_s_5768487bb9f31a37"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5768487bb9f31a37)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5768487bb9f31a37)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5768487bb9f31a37)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5768487bb9f31a37)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5768487bb9f31a37)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5768487bb9f31a37)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5768487bb9f31a37)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5768487bb9f31a37)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5768487bb9f31a37)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5768487bb9f31a37)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5768487bb9f31a37)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5768487bb9f31a37)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5768487bb9f31a37)]
    fn reference_5768487bb9f31a37(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5768487bb9f31a37"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a831d98ae00e6847(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A831D98AE00E6847,
        GROUP_NAME,
        "count_java_checkstylemeta_xml_a831d98ae00e6847"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a831d98ae00e6847)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a831d98ae00e6847)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a831d98ae00e6847)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a831d98ae00e6847)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a831d98ae00e6847)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a831d98ae00e6847)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a831d98ae00e6847)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a831d98ae00e6847)]
    #[bench::space_run(args = (8usize), setup = setup_native_a831d98ae00e6847)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a831d98ae00e6847)]
    #[bench::alternating(args = (10usize), setup = setup_native_a831d98ae00e6847)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a831d98ae00e6847)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a831d98ae00e6847)]
    fn native_a831d98ae00e6847(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a831d98ae00e6847"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a831d98ae00e6847(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A831D98AE00E6847,
        GROUP_NAME,
        "count_rust_checkstylemeta_xml_a831d98ae00e6847"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a831d98ae00e6847)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a831d98ae00e6847)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a831d98ae00e6847)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a831d98ae00e6847)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a831d98ae00e6847)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a831d98ae00e6847)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a831d98ae00e6847)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a831d98ae00e6847)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a831d98ae00e6847)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a831d98ae00e6847)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a831d98ae00e6847)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a831d98ae00e6847)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a831d98ae00e6847)]
    fn rust_a831d98ae00e6847(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a831d98ae00e6847"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a831d98ae00e6847(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A831D98AE00E6847,
        GROUP_NAME,
        "count_rust_checkstylemeta_xml_a831d98ae00e6847"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a831d98ae00e6847)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a831d98ae00e6847)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a831d98ae00e6847)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a831d98ae00e6847)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a831d98ae00e6847)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a831d98ae00e6847)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a831d98ae00e6847)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a831d98ae00e6847)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a831d98ae00e6847)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a831d98ae00e6847)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a831d98ae00e6847)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a831d98ae00e6847)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a831d98ae00e6847)]
    fn reference_a831d98ae00e6847(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a831d98ae00e6847"
        );
        std::hint::black_box(result)
    }
    fn setup_native_967aee2649f393c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_967AEE2649F393C7,
        GROUP_NAME,
        "count_java_merge_with_strategy_failed_967aee2649f393c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_967aee2649f393c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_967aee2649f393c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_967aee2649f393c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_967aee2649f393c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_967aee2649f393c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_967aee2649f393c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_967aee2649f393c7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_967aee2649f393c7)]
    #[bench::space_run(args = (8usize), setup = setup_native_967aee2649f393c7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_967aee2649f393c7)]
    #[bench::alternating(args = (10usize), setup = setup_native_967aee2649f393c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_967aee2649f393c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_967aee2649f393c7)]
    fn native_967aee2649f393c7(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_967aee2649f393c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_967aee2649f393c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_967AEE2649F393C7,
        GROUP_NAME,
        "count_rust_merge_with_strategy_failed_967aee2649f393c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_967aee2649f393c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_967aee2649f393c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_967aee2649f393c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_967aee2649f393c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_967aee2649f393c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_967aee2649f393c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_967aee2649f393c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_967aee2649f393c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_967aee2649f393c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_967aee2649f393c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_967aee2649f393c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_967aee2649f393c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_967aee2649f393c7)]
    fn rust_967aee2649f393c7(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_967aee2649f393c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_967aee2649f393c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_967AEE2649F393C7,
        GROUP_NAME,
        "count_rust_merge_with_strategy_failed_967aee2649f393c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_967aee2649f393c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_967aee2649f393c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_967aee2649f393c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_967aee2649f393c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_967aee2649f393c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_967aee2649f393c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_967aee2649f393c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_967aee2649f393c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_967aee2649f393c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_967aee2649f393c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_967aee2649f393c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_967aee2649f393c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_967aee2649f393c7)]
    fn reference_967aee2649f393c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_967aee2649f393c7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2beba0a3c6f9774f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2BEBA0A3C6F9774F,
        GROUP_NAME,
        "count_java_s_rename_to_s_2beba0a3c6f9774f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2beba0a3c6f9774f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2beba0a3c6f9774f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2beba0a3c6f9774f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2beba0a3c6f9774f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2beba0a3c6f9774f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2beba0a3c6f9774f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2beba0a3c6f9774f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2beba0a3c6f9774f)]
    #[bench::space_run(args = (8usize), setup = setup_native_2beba0a3c6f9774f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2beba0a3c6f9774f)]
    #[bench::alternating(args = (10usize), setup = setup_native_2beba0a3c6f9774f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2beba0a3c6f9774f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2beba0a3c6f9774f)]
    fn native_2beba0a3c6f9774f(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2beba0a3c6f9774f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2beba0a3c6f9774f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2BEBA0A3C6F9774F,
        GROUP_NAME,
        "count_rust_s_rename_to_s_2beba0a3c6f9774f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2beba0a3c6f9774f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2beba0a3c6f9774f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2beba0a3c6f9774f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2beba0a3c6f9774f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2beba0a3c6f9774f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2beba0a3c6f9774f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2beba0a3c6f9774f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2beba0a3c6f9774f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2beba0a3c6f9774f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2beba0a3c6f9774f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2beba0a3c6f9774f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2beba0a3c6f9774f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2beba0a3c6f9774f)]
    fn rust_2beba0a3c6f9774f(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2beba0a3c6f9774f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2beba0a3c6f9774f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2BEBA0A3C6F9774F,
        GROUP_NAME,
        "count_rust_s_rename_to_s_2beba0a3c6f9774f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2beba0a3c6f9774f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2beba0a3c6f9774f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2beba0a3c6f9774f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2beba0a3c6f9774f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2beba0a3c6f9774f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2beba0a3c6f9774f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2beba0a3c6f9774f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2beba0a3c6f9774f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2beba0a3c6f9774f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2beba0a3c6f9774f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2beba0a3c6f9774f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2beba0a3c6f9774f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2beba0a3c6f9774f)]
    fn reference_2beba0a3c6f9774f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2beba0a3c6f9774f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_701d7b0cf3fe27be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_701D7B0CF3FE27BE,
        GROUP_NAME,
        "count_java_s_rename_from_s_701d7b0cf3fe27be"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_701d7b0cf3fe27be)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_701d7b0cf3fe27be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_701d7b0cf3fe27be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_701d7b0cf3fe27be)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_701d7b0cf3fe27be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_701d7b0cf3fe27be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_701d7b0cf3fe27be)]
    #[bench::zero_run(args = (7usize), setup = setup_native_701d7b0cf3fe27be)]
    #[bench::space_run(args = (8usize), setup = setup_native_701d7b0cf3fe27be)]
    #[bench::newline_run(args = (9usize), setup = setup_native_701d7b0cf3fe27be)]
    #[bench::alternating(args = (10usize), setup = setup_native_701d7b0cf3fe27be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_701d7b0cf3fe27be)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_701d7b0cf3fe27be)]
    fn native_701d7b0cf3fe27be(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_701d7b0cf3fe27be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_701d7b0cf3fe27be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_701D7B0CF3FE27BE,
        GROUP_NAME,
        "count_rust_s_rename_from_s_701d7b0cf3fe27be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_701d7b0cf3fe27be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_701d7b0cf3fe27be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_701d7b0cf3fe27be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_701d7b0cf3fe27be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_701d7b0cf3fe27be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_701d7b0cf3fe27be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_701d7b0cf3fe27be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_701d7b0cf3fe27be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_701d7b0cf3fe27be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_701d7b0cf3fe27be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_701d7b0cf3fe27be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_701d7b0cf3fe27be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_701d7b0cf3fe27be)]
    fn rust_701d7b0cf3fe27be(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_701d7b0cf3fe27be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_701d7b0cf3fe27be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_701D7B0CF3FE27BE,
        GROUP_NAME,
        "count_rust_s_rename_from_s_701d7b0cf3fe27be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_701d7b0cf3fe27be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_701d7b0cf3fe27be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_701d7b0cf3fe27be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_701d7b0cf3fe27be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_701d7b0cf3fe27be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_701d7b0cf3fe27be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_701d7b0cf3fe27be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_701d7b0cf3fe27be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_701d7b0cf3fe27be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_701d7b0cf3fe27be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_701d7b0cf3fe27be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_701d7b0cf3fe27be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_701d7b0cf3fe27be)]
    fn reference_701d7b0cf3fe27be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_701d7b0cf3fe27be"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dd3a44a0c90ed18f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DD3A44A0C90ED18F,
        GROUP_NAME,
        "count_java_s_dev_w_s_dd3a44a0c90ed18f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dd3a44a0c90ed18f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dd3a44a0c90ed18f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dd3a44a0c90ed18f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dd3a44a0c90ed18f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dd3a44a0c90ed18f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dd3a44a0c90ed18f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dd3a44a0c90ed18f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dd3a44a0c90ed18f)]
    #[bench::space_run(args = (8usize), setup = setup_native_dd3a44a0c90ed18f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dd3a44a0c90ed18f)]
    #[bench::alternating(args = (10usize), setup = setup_native_dd3a44a0c90ed18f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dd3a44a0c90ed18f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dd3a44a0c90ed18f)]
    fn native_dd3a44a0c90ed18f(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dd3a44a0c90ed18f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd3a44a0c90ed18f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD3A44A0C90ED18F,
        GROUP_NAME,
        "count_rust_s_dev_w_s_dd3a44a0c90ed18f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd3a44a0c90ed18f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd3a44a0c90ed18f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd3a44a0c90ed18f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd3a44a0c90ed18f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd3a44a0c90ed18f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd3a44a0c90ed18f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd3a44a0c90ed18f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd3a44a0c90ed18f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd3a44a0c90ed18f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd3a44a0c90ed18f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd3a44a0c90ed18f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd3a44a0c90ed18f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd3a44a0c90ed18f)]
    fn rust_dd3a44a0c90ed18f(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd3a44a0c90ed18f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd3a44a0c90ed18f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD3A44A0C90ED18F,
        GROUP_NAME,
        "count_rust_s_dev_w_s_dd3a44a0c90ed18f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd3a44a0c90ed18f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd3a44a0c90ed18f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd3a44a0c90ed18f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd3a44a0c90ed18f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd3a44a0c90ed18f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd3a44a0c90ed18f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd3a44a0c90ed18f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd3a44a0c90ed18f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd3a44a0c90ed18f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd3a44a0c90ed18f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd3a44a0c90ed18f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd3a44a0c90ed18f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd3a44a0c90ed18f)]
    fn reference_dd3a44a0c90ed18f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd3a44a0c90ed18f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e884c428ed955041(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E884C428ED955041,
        GROUP_NAME,
        "count_java_pattern_e884c428ed955041"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e884c428ed955041)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e884c428ed955041)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e884c428ed955041)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e884c428ed955041)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e884c428ed955041)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e884c428ed955041)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e884c428ed955041)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e884c428ed955041)]
    #[bench::space_run(args = (8usize), setup = setup_native_e884c428ed955041)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e884c428ed955041)]
    #[bench::alternating(args = (10usize), setup = setup_native_e884c428ed955041)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e884c428ed955041)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e884c428ed955041)]
    fn native_e884c428ed955041(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e884c428ed955041"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e884c428ed955041(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E884C428ED955041,
        GROUP_NAME,
        "count_rust_pattern_e884c428ed955041"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e884c428ed955041)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e884c428ed955041)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e884c428ed955041)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e884c428ed955041)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e884c428ed955041)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e884c428ed955041)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e884c428ed955041)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e884c428ed955041)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e884c428ed955041)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e884c428ed955041)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e884c428ed955041)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e884c428ed955041)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e884c428ed955041)]
    fn rust_e884c428ed955041(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e884c428ed955041"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e884c428ed955041(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E884C428ED955041,
        GROUP_NAME,
        "count_rust_pattern_e884c428ed955041"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e884c428ed955041)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e884c428ed955041)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e884c428ed955041)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e884c428ed955041)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e884c428ed955041)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e884c428ed955041)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e884c428ed955041)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e884c428ed955041)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e884c428ed955041)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e884c428ed955041)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e884c428ed955041)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e884c428ed955041)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e884c428ed955041)]
    fn reference_e884c428ed955041(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e884c428ed955041"
        );
        std::hint::black_box(result)
    }
    fn setup_native_09c6ccc413bfa9de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_09C6CCC413BFA9DE, GROUP_NAME, "count_java_l_09c6ccc413bfa9de")]
    #[bench::empty(args = (0usize), setup = setup_native_09c6ccc413bfa9de)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09c6ccc413bfa9de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09c6ccc413bfa9de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09c6ccc413bfa9de)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09c6ccc413bfa9de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09c6ccc413bfa9de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09c6ccc413bfa9de)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09c6ccc413bfa9de)]
    #[bench::space_run(args = (8usize), setup = setup_native_09c6ccc413bfa9de)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09c6ccc413bfa9de)]
    #[bench::alternating(args = (10usize), setup = setup_native_09c6ccc413bfa9de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09c6ccc413bfa9de)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09c6ccc413bfa9de)]
    fn native_09c6ccc413bfa9de(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09c6ccc413bfa9de"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09c6ccc413bfa9de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_09C6CCC413BFA9DE, GROUP_NAME, "count_rust_l_09c6ccc413bfa9de")]
    #[bench::empty(args = (0usize), setup = setup_rust_09c6ccc413bfa9de)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09c6ccc413bfa9de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09c6ccc413bfa9de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09c6ccc413bfa9de)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09c6ccc413bfa9de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09c6ccc413bfa9de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09c6ccc413bfa9de)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09c6ccc413bfa9de)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09c6ccc413bfa9de)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09c6ccc413bfa9de)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09c6ccc413bfa9de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09c6ccc413bfa9de)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09c6ccc413bfa9de)]
    fn rust_09c6ccc413bfa9de(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09c6ccc413bfa9de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09c6ccc413bfa9de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09C6CCC413BFA9DE,
        GROUP_NAME,
        "count_rust_l_09c6ccc413bfa9de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09c6ccc413bfa9de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09c6ccc413bfa9de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09c6ccc413bfa9de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09c6ccc413bfa9de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09c6ccc413bfa9de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09c6ccc413bfa9de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09c6ccc413bfa9de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09c6ccc413bfa9de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09c6ccc413bfa9de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09c6ccc413bfa9de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09c6ccc413bfa9de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09c6ccc413bfa9de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09c6ccc413bfa9de)]
    fn reference_09c6ccc413bfa9de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09c6ccc413bfa9de"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a86d2b6cab8b8f51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A86D2B6CAB8B8F51,
        GROUP_NAME,
        "count_java_info_running_a86d2b6cab8b8f51"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a86d2b6cab8b8f51)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a86d2b6cab8b8f51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a86d2b6cab8b8f51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a86d2b6cab8b8f51)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a86d2b6cab8b8f51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a86d2b6cab8b8f51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a86d2b6cab8b8f51)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a86d2b6cab8b8f51)]
    #[bench::space_run(args = (8usize), setup = setup_native_a86d2b6cab8b8f51)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a86d2b6cab8b8f51)]
    #[bench::alternating(args = (10usize), setup = setup_native_a86d2b6cab8b8f51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a86d2b6cab8b8f51)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a86d2b6cab8b8f51)]
    fn native_a86d2b6cab8b8f51(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a86d2b6cab8b8f51"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a86d2b6cab8b8f51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A86D2B6CAB8B8F51,
        GROUP_NAME,
        "count_rust_info_running_a86d2b6cab8b8f51"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a86d2b6cab8b8f51)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a86d2b6cab8b8f51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a86d2b6cab8b8f51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a86d2b6cab8b8f51)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a86d2b6cab8b8f51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a86d2b6cab8b8f51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a86d2b6cab8b8f51)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a86d2b6cab8b8f51)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a86d2b6cab8b8f51)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a86d2b6cab8b8f51)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a86d2b6cab8b8f51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a86d2b6cab8b8f51)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a86d2b6cab8b8f51)]
    fn rust_a86d2b6cab8b8f51(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a86d2b6cab8b8f51"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a86d2b6cab8b8f51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A86D2B6CAB8B8F51,
        GROUP_NAME,
        "count_rust_info_running_a86d2b6cab8b8f51"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a86d2b6cab8b8f51)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a86d2b6cab8b8f51)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a86d2b6cab8b8f51)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a86d2b6cab8b8f51)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a86d2b6cab8b8f51)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a86d2b6cab8b8f51)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a86d2b6cab8b8f51)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a86d2b6cab8b8f51)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a86d2b6cab8b8f51)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a86d2b6cab8b8f51)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a86d2b6cab8b8f51)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a86d2b6cab8b8f51)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a86d2b6cab8b8f51)]
    fn reference_a86d2b6cab8b8f51(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a86d2b6cab8b8f51"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dd473ba5438a0087(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_DD473BA5438A0087, GROUP_NAME, "count_java_set_dd473ba5438a0087")]
    #[bench::empty(args = (0usize), setup = setup_native_dd473ba5438a0087)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dd473ba5438a0087)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dd473ba5438a0087)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dd473ba5438a0087)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dd473ba5438a0087)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dd473ba5438a0087)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dd473ba5438a0087)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dd473ba5438a0087)]
    #[bench::space_run(args = (8usize), setup = setup_native_dd473ba5438a0087)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dd473ba5438a0087)]
    #[bench::alternating(args = (10usize), setup = setup_native_dd473ba5438a0087)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dd473ba5438a0087)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dd473ba5438a0087)]
    fn native_dd473ba5438a0087(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dd473ba5438a0087"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd473ba5438a0087(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DD473BA5438A0087, GROUP_NAME, "count_rust_set_dd473ba5438a0087")]
    #[bench::empty(args = (0usize), setup = setup_rust_dd473ba5438a0087)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd473ba5438a0087)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd473ba5438a0087)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd473ba5438a0087)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd473ba5438a0087)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd473ba5438a0087)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd473ba5438a0087)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd473ba5438a0087)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd473ba5438a0087)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd473ba5438a0087)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd473ba5438a0087)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd473ba5438a0087)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd473ba5438a0087)]
    fn rust_dd473ba5438a0087(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd473ba5438a0087"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd473ba5438a0087(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD473BA5438A0087,
        GROUP_NAME,
        "count_rust_set_dd473ba5438a0087"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd473ba5438a0087)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd473ba5438a0087)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd473ba5438a0087)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd473ba5438a0087)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd473ba5438a0087)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd473ba5438a0087)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd473ba5438a0087)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd473ba5438a0087)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd473ba5438a0087)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd473ba5438a0087)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd473ba5438a0087)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd473ba5438a0087)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd473ba5438a0087)]
    fn reference_dd473ba5438a0087(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd473ba5438a0087"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4fc07c4dda4efada(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4FC07C4DDA4EFADA,
        GROUP_NAME,
        "count_java_r_enter_passphrase_for_4fc07c4dda4efada"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4fc07c4dda4efada)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4fc07c4dda4efada)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4fc07c4dda4efada)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4fc07c4dda4efada)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4fc07c4dda4efada)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4fc07c4dda4efada)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4fc07c4dda4efada)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4fc07c4dda4efada)]
    #[bench::space_run(args = (8usize), setup = setup_native_4fc07c4dda4efada)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4fc07c4dda4efada)]
    #[bench::alternating(args = (10usize), setup = setup_native_4fc07c4dda4efada)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4fc07c4dda4efada)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4fc07c4dda4efada)]
    fn native_4fc07c4dda4efada(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4fc07c4dda4efada"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4fc07c4dda4efada(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4FC07C4DDA4EFADA,
        GROUP_NAME,
        "count_rust_r_enter_passphrase_for_4fc07c4dda4efada"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4fc07c4dda4efada)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4fc07c4dda4efada)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4fc07c4dda4efada)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4fc07c4dda4efada)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4fc07c4dda4efada)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4fc07c4dda4efada)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4fc07c4dda4efada)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4fc07c4dda4efada)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4fc07c4dda4efada)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4fc07c4dda4efada)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4fc07c4dda4efada)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4fc07c4dda4efada)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4fc07c4dda4efada)]
    fn rust_4fc07c4dda4efada(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4fc07c4dda4efada"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4fc07c4dda4efada(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FC07C4DDA4EFADA,
        GROUP_NAME,
        "count_rust_r_enter_passphrase_for_4fc07c4dda4efada"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4fc07c4dda4efada)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4fc07c4dda4efada)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4fc07c4dda4efada)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4fc07c4dda4efada)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4fc07c4dda4efada)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4fc07c4dda4efada)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4fc07c4dda4efada)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4fc07c4dda4efada)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4fc07c4dda4efada)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4fc07c4dda4efada)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4fc07c4dda4efada)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4fc07c4dda4efada)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4fc07c4dda4efada)]
    fn reference_4fc07c4dda4efada(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4fc07c4dda4efada"
        );
        std::hint::black_box(result)
    }
    fn setup_native_71bdfe5394c1538e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_71BDFE5394C1538E,
        GROUP_NAME,
        "count_java_r_enter_pin_for_71bdfe5394c1538e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_71bdfe5394c1538e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_71bdfe5394c1538e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_71bdfe5394c1538e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_71bdfe5394c1538e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_71bdfe5394c1538e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_71bdfe5394c1538e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_71bdfe5394c1538e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_71bdfe5394c1538e)]
    #[bench::space_run(args = (8usize), setup = setup_native_71bdfe5394c1538e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_71bdfe5394c1538e)]
    #[bench::alternating(args = (10usize), setup = setup_native_71bdfe5394c1538e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_71bdfe5394c1538e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_71bdfe5394c1538e)]
    fn native_71bdfe5394c1538e(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_71bdfe5394c1538e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71bdfe5394c1538e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_71BDFE5394C1538E,
        GROUP_NAME,
        "count_rust_r_enter_pin_for_71bdfe5394c1538e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_71bdfe5394c1538e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71bdfe5394c1538e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71bdfe5394c1538e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71bdfe5394c1538e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71bdfe5394c1538e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71bdfe5394c1538e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71bdfe5394c1538e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71bdfe5394c1538e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71bdfe5394c1538e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71bdfe5394c1538e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71bdfe5394c1538e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71bdfe5394c1538e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71bdfe5394c1538e)]
    fn rust_71bdfe5394c1538e(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71bdfe5394c1538e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71bdfe5394c1538e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71BDFE5394C1538E,
        GROUP_NAME,
        "count_rust_r_enter_pin_for_71bdfe5394c1538e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71bdfe5394c1538e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71bdfe5394c1538e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71bdfe5394c1538e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71bdfe5394c1538e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71bdfe5394c1538e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71bdfe5394c1538e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71bdfe5394c1538e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71bdfe5394c1538e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71bdfe5394c1538e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71bdfe5394c1538e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71bdfe5394c1538e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71bdfe5394c1538e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71bdfe5394c1538e)]
    fn reference_71bdfe5394c1538e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71bdfe5394c1538e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ece2d94d81d73fd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ECE2D94D81D73FD3,
        GROUP_NAME,
        "count_java_pattern_ece2d94d81d73fd3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ece2d94d81d73fd3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ece2d94d81d73fd3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ece2d94d81d73fd3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ece2d94d81d73fd3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ece2d94d81d73fd3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ece2d94d81d73fd3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ece2d94d81d73fd3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ece2d94d81d73fd3)]
    #[bench::space_run(args = (8usize), setup = setup_native_ece2d94d81d73fd3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ece2d94d81d73fd3)]
    #[bench::alternating(args = (10usize), setup = setup_native_ece2d94d81d73fd3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ece2d94d81d73fd3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ece2d94d81d73fd3)]
    fn native_ece2d94d81d73fd3(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ece2d94d81d73fd3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ece2d94d81d73fd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ECE2D94D81D73FD3,
        GROUP_NAME,
        "count_rust_pattern_ece2d94d81d73fd3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ece2d94d81d73fd3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ece2d94d81d73fd3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ece2d94d81d73fd3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ece2d94d81d73fd3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ece2d94d81d73fd3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ece2d94d81d73fd3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ece2d94d81d73fd3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ece2d94d81d73fd3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ece2d94d81d73fd3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ece2d94d81d73fd3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ece2d94d81d73fd3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ece2d94d81d73fd3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ece2d94d81d73fd3)]
    fn rust_ece2d94d81d73fd3(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ece2d94d81d73fd3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ece2d94d81d73fd3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ECE2D94D81D73FD3,
        GROUP_NAME,
        "count_rust_pattern_ece2d94d81d73fd3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ece2d94d81d73fd3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ece2d94d81d73fd3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ece2d94d81d73fd3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ece2d94d81d73fd3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ece2d94d81d73fd3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ece2d94d81d73fd3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ece2d94d81d73fd3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ece2d94d81d73fd3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ece2d94d81d73fd3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ece2d94d81d73fd3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ece2d94d81d73fd3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ece2d94d81d73fd3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ece2d94d81d73fd3)]
    fn reference_ece2d94d81d73fd3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ece2d94d81d73fd3"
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
                criterion::BenchmarkId::new(NATIVE_8D5199DB8A2E0906.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8d5199db8a2e0906(regime);
                    bencher.iter(|| native_8d5199db8a2e0906(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D5199DB8A2E0906.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d5199db8a2e0906(regime);
                    bencher.iter(|| rust_8d5199db8a2e0906(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D5199DB8A2E0906.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d5199db8a2e0906(regime);
                    bencher.iter(|| reference_8d5199db8a2e0906(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0953710165D2538B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0953710165d2538b(regime);
                    bencher.iter(|| native_0953710165d2538b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0953710165D2538B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0953710165d2538b(regime);
                    bencher.iter(|| rust_0953710165d2538b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0953710165D2538B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0953710165d2538b(regime);
                    bencher.iter(|| reference_0953710165d2538b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7E05D97F4B7D43F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7e05d97f4b7d43f4(regime);
                    bencher.iter(|| native_7e05d97f4b7d43f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E05D97F4B7D43F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e05d97f4b7d43f4(regime);
                    bencher.iter(|| rust_7e05d97f4b7d43f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E05D97F4B7D43F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e05d97f4b7d43f4(regime);
                    bencher.iter(|| reference_7e05d97f4b7d43f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_96E921BBC6C6133F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_96e921bbc6c6133f(regime);
                    bencher.iter(|| rust_96e921bbc6c6133f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_96E921BBC6C6133F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_96e921bbc6c6133f(regime);
                    bencher.iter(|| reference_96e921bbc6c6133f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_516BA2493791507D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_516ba2493791507d(regime);
                    bencher.iter(|| native_516ba2493791507d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_516BA2493791507D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_516ba2493791507d(regime);
                    bencher.iter(|| rust_516ba2493791507d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_516BA2493791507D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_516ba2493791507d(regime);
                    bencher.iter(|| reference_516ba2493791507d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_292C133F73D502B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_292c133f73d502b6(regime);
                    bencher.iter(|| native_292c133f73d502b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_292C133F73D502B6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_292c133f73d502b6(regime);
                    bencher.iter(|| rust_292c133f73d502b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_292C133F73D502B6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_292c133f73d502b6(regime);
                    bencher.iter(|| reference_292c133f73d502b6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2F83015F02916A6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2f83015f02916a6e(regime);
                    bencher.iter(|| native_2f83015f02916a6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F83015F02916A6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f83015f02916a6e(regime);
                    bencher.iter(|| rust_2f83015f02916a6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F83015F02916A6E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f83015f02916a6e(regime);
                    bencher.iter(|| reference_2f83015f02916a6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2F964EAD8BD7EE41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2f964ead8bd7ee41(regime);
                    bencher.iter(|| native_2f964ead8bd7ee41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2F964EAD8BD7EE41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2f964ead8bd7ee41(regime);
                    bencher.iter(|| rust_2f964ead8bd7ee41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F964EAD8BD7EE41.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f964ead8bd7ee41(regime);
                    bencher.iter(|| reference_2f964ead8bd7ee41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5765DF3BBA278E5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5765df3bba278e5b(regime);
                    bencher.iter(|| native_5765df3bba278e5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5765DF3BBA278E5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5765df3bba278e5b(regime);
                    bencher.iter(|| rust_5765df3bba278e5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5765DF3BBA278E5B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5765df3bba278e5b(regime);
                    bencher.iter(|| reference_5765df3bba278e5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6855636C3D8A073F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6855636c3d8a073f(regime);
                    bencher.iter(|| native_6855636c3d8a073f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6855636C3D8A073F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6855636c3d8a073f(regime);
                    bencher.iter(|| rust_6855636c3d8a073f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6855636C3D8A073F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6855636c3d8a073f(regime);
                    bencher.iter(|| reference_6855636c3d8a073f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8A2AA878763BB3B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8a2aa878763bb3b7(regime);
                    bencher.iter(|| native_8a2aa878763bb3b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8A2AA878763BB3B7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8a2aa878763bb3b7(regime);
                    bencher.iter(|| rust_8a2aa878763bb3b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8A2AA878763BB3B7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8a2aa878763bb3b7(regime);
                    bencher.iter(|| reference_8a2aa878763bb3b7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BDB94EB9FD699F5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bdb94eb9fd699f5e(regime);
                    bencher.iter(|| native_bdb94eb9fd699f5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BDB94EB9FD699F5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bdb94eb9fd699f5e(regime);
                    bencher.iter(|| rust_bdb94eb9fd699f5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BDB94EB9FD699F5E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bdb94eb9fd699f5e(regime);
                    bencher.iter(|| reference_bdb94eb9fd699f5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C20906AB6DABCBD2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c20906ab6dabcbd2(regime);
                    bencher.iter(|| native_c20906ab6dabcbd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C20906AB6DABCBD2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c20906ab6dabcbd2(regime);
                    bencher.iter(|| rust_c20906ab6dabcbd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C20906AB6DABCBD2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c20906ab6dabcbd2(regime);
                    bencher.iter(|| reference_c20906ab6dabcbd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C8742AA897F35676.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c8742aa897f35676(regime);
                    bencher.iter(|| native_c8742aa897f35676(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C8742AA897F35676.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c8742aa897f35676(regime);
                    bencher.iter(|| rust_c8742aa897f35676(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8742AA897F35676.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8742aa897f35676(regime);
                    bencher.iter(|| reference_c8742aa897f35676(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D47D872AC02C1532.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d47d872ac02c1532(regime);
                    bencher.iter(|| native_d47d872ac02c1532(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D47D872AC02C1532.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d47d872ac02c1532(regime);
                    bencher.iter(|| rust_d47d872ac02c1532(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D47D872AC02C1532.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d47d872ac02c1532(regime);
                    bencher.iter(|| reference_d47d872ac02c1532(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D7E7BBACD49C080F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d7e7bbacd49c080f(regime);
                    bencher.iter(|| native_d7e7bbacd49c080f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D7E7BBACD49C080F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d7e7bbacd49c080f(regime);
                    bencher.iter(|| rust_d7e7bbacd49c080f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D7E7BBACD49C080F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d7e7bbacd49c080f(regime);
                    bencher.iter(|| reference_d7e7bbacd49c080f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F01FAF3118909C51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f01faf3118909c51(regime);
                    bencher.iter(|| native_f01faf3118909c51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F01FAF3118909C51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f01faf3118909c51(regime);
                    bencher.iter(|| rust_f01faf3118909c51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F01FAF3118909C51.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f01faf3118909c51(regime);
                    bencher.iter(|| reference_f01faf3118909c51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_947E730BCB10D503.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_947e730bcb10d503(regime);
                    bencher.iter(|| native_947e730bcb10d503(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_947E730BCB10D503.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_947e730bcb10d503(regime);
                    bencher.iter(|| rust_947e730bcb10d503(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_947E730BCB10D503.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_947e730bcb10d503(regime);
                    bencher.iter(|| reference_947e730bcb10d503(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B4B0C00FC6C7FDB1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b4b0c00fc6c7fdb1(regime);
                    bencher.iter(|| native_b4b0c00fc6c7fdb1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B4B0C00FC6C7FDB1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b4b0c00fc6c7fdb1(regime);
                    bencher.iter(|| rust_b4b0c00fc6c7fdb1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B4B0C00FC6C7FDB1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b4b0c00fc6c7fdb1(regime);
                    bencher.iter(|| reference_b4b0c00fc6c7fdb1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5768487BB9F31A37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5768487bb9f31a37(regime);
                    bencher.iter(|| native_5768487bb9f31a37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5768487BB9F31A37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5768487bb9f31a37(regime);
                    bencher.iter(|| rust_5768487bb9f31a37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5768487BB9F31A37.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5768487bb9f31a37(regime);
                    bencher.iter(|| reference_5768487bb9f31a37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A831D98AE00E6847.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a831d98ae00e6847(regime);
                    bencher.iter(|| native_a831d98ae00e6847(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A831D98AE00E6847.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a831d98ae00e6847(regime);
                    bencher.iter(|| rust_a831d98ae00e6847(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A831D98AE00E6847.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a831d98ae00e6847(regime);
                    bencher.iter(|| reference_a831d98ae00e6847(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_967AEE2649F393C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_967aee2649f393c7(regime);
                    bencher.iter(|| native_967aee2649f393c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_967AEE2649F393C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_967aee2649f393c7(regime);
                    bencher.iter(|| rust_967aee2649f393c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_967AEE2649F393C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_967aee2649f393c7(regime);
                    bencher.iter(|| reference_967aee2649f393c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2BEBA0A3C6F9774F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2beba0a3c6f9774f(regime);
                    bencher.iter(|| native_2beba0a3c6f9774f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2BEBA0A3C6F9774F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2beba0a3c6f9774f(regime);
                    bencher.iter(|| rust_2beba0a3c6f9774f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2BEBA0A3C6F9774F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2beba0a3c6f9774f(regime);
                    bencher.iter(|| reference_2beba0a3c6f9774f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_701D7B0CF3FE27BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_701d7b0cf3fe27be(regime);
                    bencher.iter(|| native_701d7b0cf3fe27be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_701D7B0CF3FE27BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_701d7b0cf3fe27be(regime);
                    bencher.iter(|| rust_701d7b0cf3fe27be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_701D7B0CF3FE27BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_701d7b0cf3fe27be(regime);
                    bencher.iter(|| reference_701d7b0cf3fe27be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DD3A44A0C90ED18F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dd3a44a0c90ed18f(regime);
                    bencher.iter(|| native_dd3a44a0c90ed18f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD3A44A0C90ED18F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd3a44a0c90ed18f(regime);
                    bencher.iter(|| rust_dd3a44a0c90ed18f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD3A44A0C90ED18F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd3a44a0c90ed18f(regime);
                    bencher.iter(|| reference_dd3a44a0c90ed18f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E884C428ED955041.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e884c428ed955041(regime);
                    bencher.iter(|| native_e884c428ed955041(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E884C428ED955041.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e884c428ed955041(regime);
                    bencher.iter(|| rust_e884c428ed955041(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E884C428ED955041.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e884c428ed955041(regime);
                    bencher.iter(|| reference_e884c428ed955041(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_09C6CCC413BFA9DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09c6ccc413bfa9de(regime);
                    bencher.iter(|| native_09c6ccc413bfa9de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09C6CCC413BFA9DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09c6ccc413bfa9de(regime);
                    bencher.iter(|| rust_09c6ccc413bfa9de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09C6CCC413BFA9DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09c6ccc413bfa9de(regime);
                    bencher.iter(|| reference_09c6ccc413bfa9de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A86D2B6CAB8B8F51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a86d2b6cab8b8f51(regime);
                    bencher.iter(|| native_a86d2b6cab8b8f51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A86D2B6CAB8B8F51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a86d2b6cab8b8f51(regime);
                    bencher.iter(|| rust_a86d2b6cab8b8f51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A86D2B6CAB8B8F51.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a86d2b6cab8b8f51(regime);
                    bencher.iter(|| reference_a86d2b6cab8b8f51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DD473BA5438A0087.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dd473ba5438a0087(regime);
                    bencher.iter(|| native_dd473ba5438a0087(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD473BA5438A0087.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd473ba5438a0087(regime);
                    bencher.iter(|| rust_dd473ba5438a0087(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD473BA5438A0087.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd473ba5438a0087(regime);
                    bencher.iter(|| reference_dd473ba5438a0087(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4FC07C4DDA4EFADA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4fc07c4dda4efada(regime);
                    bencher.iter(|| native_4fc07c4dda4efada(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FC07C4DDA4EFADA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4fc07c4dda4efada(regime);
                    bencher.iter(|| rust_4fc07c4dda4efada(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FC07C4DDA4EFADA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4fc07c4dda4efada(regime);
                    bencher.iter(|| reference_4fc07c4dda4efada(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_71BDFE5394C1538E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_71bdfe5394c1538e(regime);
                    bencher.iter(|| native_71bdfe5394c1538e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71BDFE5394C1538E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71bdfe5394c1538e(regime);
                    bencher.iter(|| rust_71bdfe5394c1538e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71BDFE5394C1538E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71bdfe5394c1538e(regime);
                    bencher.iter(|| reference_71bdfe5394c1538e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ECE2D94D81D73FD3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ece2d94d81d73fd3(regime);
                    bencher.iter(|| native_ece2d94d81d73fd3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ECE2D94D81D73FD3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ece2d94d81d73fd3(regime);
                    bencher.iter(|| rust_ece2d94d81d73fd3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ECE2D94D81D73FD3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ece2d94d81d73fd3(regime);
                    bencher.iter(|| reference_ece2d94d81d73fd3(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_8D5199DB8A2E0906 , RUST_8D5199DB8A2E0906 , REFERENCE_8D5199DB8A2E0906 , NATIVE_0953710165D2538B , RUST_0953710165D2538B , REFERENCE_0953710165D2538B , NATIVE_7E05D97F4B7D43F4 , RUST_7E05D97F4B7D43F4 , REFERENCE_7E05D97F4B7D43F4 , RUST_96E921BBC6C6133F , REFERENCE_96E921BBC6C6133F , NATIVE_516BA2493791507D , RUST_516BA2493791507D , REFERENCE_516BA2493791507D , NATIVE_292C133F73D502B6 , RUST_292C133F73D502B6 , REFERENCE_292C133F73D502B6 , NATIVE_2F83015F02916A6E , RUST_2F83015F02916A6E , REFERENCE_2F83015F02916A6E , NATIVE_2F964EAD8BD7EE41 , RUST_2F964EAD8BD7EE41 , REFERENCE_2F964EAD8BD7EE41 , NATIVE_5765DF3BBA278E5B , RUST_5765DF3BBA278E5B , REFERENCE_5765DF3BBA278E5B , NATIVE_6855636C3D8A073F , RUST_6855636C3D8A073F , REFERENCE_6855636C3D8A073F , NATIVE_8A2AA878763BB3B7 , RUST_8A2AA878763BB3B7 , REFERENCE_8A2AA878763BB3B7 , NATIVE_BDB94EB9FD699F5E , RUST_BDB94EB9FD699F5E , REFERENCE_BDB94EB9FD699F5E , NATIVE_C20906AB6DABCBD2 , RUST_C20906AB6DABCBD2 , REFERENCE_C20906AB6DABCBD2 , NATIVE_C8742AA897F35676 , RUST_C8742AA897F35676 , REFERENCE_C8742AA897F35676 , NATIVE_D47D872AC02C1532 , RUST_D47D872AC02C1532 , REFERENCE_D47D872AC02C1532 , NATIVE_D7E7BBACD49C080F , RUST_D7E7BBACD49C080F , REFERENCE_D7E7BBACD49C080F , NATIVE_F01FAF3118909C51 , RUST_F01FAF3118909C51 , REFERENCE_F01FAF3118909C51 , NATIVE_947E730BCB10D503 , RUST_947E730BCB10D503 , REFERENCE_947E730BCB10D503 , NATIVE_B4B0C00FC6C7FDB1 , RUST_B4B0C00FC6C7FDB1 , REFERENCE_B4B0C00FC6C7FDB1 , NATIVE_5768487BB9F31A37 , RUST_5768487BB9F31A37 , REFERENCE_5768487BB9F31A37 , NATIVE_A831D98AE00E6847 , RUST_A831D98AE00E6847 , REFERENCE_A831D98AE00E6847 , NATIVE_967AEE2649F393C7 , RUST_967AEE2649F393C7 , REFERENCE_967AEE2649F393C7 , NATIVE_2BEBA0A3C6F9774F , RUST_2BEBA0A3C6F9774F , REFERENCE_2BEBA0A3C6F9774F , NATIVE_701D7B0CF3FE27BE , RUST_701D7B0CF3FE27BE , REFERENCE_701D7B0CF3FE27BE , NATIVE_DD3A44A0C90ED18F , RUST_DD3A44A0C90ED18F , REFERENCE_DD3A44A0C90ED18F , NATIVE_E884C428ED955041 , RUST_E884C428ED955041 , REFERENCE_E884C428ED955041 , NATIVE_09C6CCC413BFA9DE , RUST_09C6CCC413BFA9DE , REFERENCE_09C6CCC413BFA9DE , NATIVE_A86D2B6CAB8B8F51 , RUST_A86D2B6CAB8B8F51 , REFERENCE_A86D2B6CAB8B8F51 , NATIVE_DD473BA5438A0087 , RUST_DD473BA5438A0087 , REFERENCE_DD473BA5438A0087 , NATIVE_4FC07C4DDA4EFADA , RUST_4FC07C4DDA4EFADA , REFERENCE_4FC07C4DDA4EFADA , NATIVE_71BDFE5394C1538E , RUST_71BDFE5394C1538E , REFERENCE_71BDFE5394C1538E , NATIVE_ECE2D94D81D73FD3 , RUST_ECE2D94D81D73FD3 , REFERENCE_ECE2D94D81D73FD3] , } , } ,);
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
